//! Owned local fixtures; never points at a connected production database.
use mafia_core::{catalog::Catalog, shop::Currency};
use mafia_server::{
    auth::{self, TelegramIdentity},
    economy::{self, EconomyError, Mutation},
    store,
};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};

async fn balance(pool: &PgPool, id: i64, currency: Currency) -> i64 {
    sqlx::query_scalar("SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency=$2")
        .bind(id)
        .bind(currency.code())
        .fetch_one(pool)
        .await
        .unwrap()
}
async fn quantity(pool: &PgPool, id: i64, code: &str) -> i32 {
    sqlx::query_scalar(
        "SELECT coalesce((SELECT quantity FROM mafia.inventory WHERE owner=$1 AND item_code=$2),0)",
    )
    .bind(id)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}
async fn fixture_credit(pool: &PgPool, id: i64, currency: Currency, amount: i64, key: &str) {
    let mut tx = pool.begin().await.unwrap();
    economy::lock_owners(&mut tx, [id]).await.unwrap();
    let op = format!("{id}:{key}");
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$3,'owned_test_fixture','{}','{}')").bind(&op).bind(id).bind(key).execute(&mut *tx).await.unwrap();
    economy::post(
        &mut tx,
        &op,
        currency,
        vec![(None, -amount), (Some(id), amount)],
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn wallets_store_and_transfers_are_atomic_and_idempotent() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED PostgreSQL economy: no local fixture URL");
        return;
    };
    assert_eq!(
        url,
        "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231"
    );
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .unwrap();
    store::migrate(&pool).await.unwrap();
    let base = 4_000_000_000_000 + auth::unix_now() % 1_000_000_000;
    let (a, b, c) = (base, base + 1, base + 2);
    for id in [a, b, c] {
        // Fresh IDs per run also make repeatable local QA independent of old sessions.
        let identity = TelegramIdentity {
            id,
            first_name: format!("Fixture {id}"),
            last_name: String::new(),
            username: Some(format!("fixture_{id}")),
            language_code: Some("uz".into()),
            is_bot: false,
        };
        let _ = auth::login(&pool, &identity, None).await.unwrap();
    }
    let catalog = Catalog::load().unwrap();
    let key = format!("daily-fixture-{}", auth::random_token());
    let (one, two) = tokio::join!(
        economy::mutate(&pool, &catalog, a, &key, Mutation::DailyBonus),
        economy::mutate(&pool, &catalog, a, &key, Mutation::DailyBonus)
    );
    let one = one.unwrap();
    let two = two.unwrap();
    assert_eq!(one["operation_id"], two["operation_id"]);
    assert_eq!(balance(&pool, a, Currency::Sc).await, 120);
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "daily-second-request",
            Mutation::DailyBonus
        )
        .await,
        Err(EconomyError::Claimed)
    ));
    let buy = Mutation::BuyItem {
        code: "protection".into(),
        quantity: 1,
        confirm_reset: false,
        expected_unit_price: None,
    };
    economy::mutate(&pool, &catalog, a, "buy-protection-one", buy.clone())
        .await
        .unwrap();
    economy::mutate(&pool, &catalog, a, "buy-protection-one", buy)
        .await
        .unwrap();
    assert_eq!(balance(&pool, a, Currency::Sc).await, 20);
    assert_eq!(quantity(&pool, a, "protection").await, 1);
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "buy-protection-one",
            Mutation::BuyItem {
                code: "protection".into(),
                quantity: 2,
                confirm_reset: false,
                expected_unit_price: None,
            }
        )
        .await,
        Err(EconomyError::Conflict)
    ));
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "buy-no-funds-case",
            Mutation::BuyItem {
                code: "protection".into(),
                quantity: 1,
                confirm_reset: false,
                expected_unit_price: None,
            }
        )
        .await,
        Err(EconomyError::Funds)
    ));
    let (x, y) = tokio::join!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "parallel-transfer-b",
            Mutation::Transfer {
                recipient_id: b,
                currency: Currency::Sc,
                amount: 15
            }
        ),
        economy::mutate(
            &pool,
            &catalog,
            a,
            "parallel-transfer-c",
            Mutation::Transfer {
                recipient_id: c,
                currency: Currency::Sc,
                amount: 15
            }
        )
    );
    assert_eq!(usize::from(x.is_ok()) + usize::from(y.is_ok()), 1);
    assert_eq!(balance(&pool, a, Currency::Sc).await, 5);
    assert_eq!(
        balance(&pool, b, Currency::Sc).await + balance(&pool, c, Currency::Sc).await,
        15
    );
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "invalid-self-transfer",
            Mutation::Transfer {
                recipient_id: a,
                currency: Currency::Sc,
                amount: 1
            }
        )
        .await,
        Err(EconomyError::Invalid)
    ));
    fixture_credit(&pool, a, Currency::Sc, 2000, &auth::random_token()).await;
    economy::mutate(
        &pool,
        &catalog,
        a,
        "exchange-sc-first",
        Mutation::Exchange {
            from: Currency::Sc,
            diamonds: 1,
        },
    )
    .await
    .unwrap();
    economy::mutate(
        &pool,
        &catalog,
        a,
        "exchange-diamond-back",
        Mutation::Exchange {
            from: Currency::Diamond,
            diamonds: 1,
        },
    )
    .await
    .unwrap();
    assert_eq!(balance(&pool, a, Currency::Sc).await, 1905);
    assert_eq!(balance(&pool, a, Currency::Diamond).await, 0);
    fixture_credit(&pool, a, Currency::Diamond, 35, &auth::random_token()).await;
    economy::mutate(
        &pool,
        &catalog,
        a,
        "buy-don-role-once",
        Mutation::BuyRole { code: "don".into() },
    )
    .await
    .unwrap();
    assert_eq!(quantity(&pool, a, "role:don").await, 1);
    let sender_vip: i64 =
        sqlx::query_scalar("SELECT vip_until FROM mafia.profiles WHERE telegram_id=$1")
            .bind(a)
            .fetch_one(&pool)
            .await
            .unwrap();
    economy::mutate(
        &pool,
        &catalog,
        a,
        "gift-month-vip-once",
        Mutation::GiftVip {
            recipient_id: b,
            period: "month".into(),
        },
    )
    .await
    .unwrap();
    let recipient_vip: i64 =
        sqlx::query_scalar("SELECT vip_until FROM mafia.profiles WHERE telegram_id=$1")
            .bind(b)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(recipient_vip > auth::unix_now() + 29 * 86400);
    assert_eq!(sender_vip, 0);
    assert_eq!(balance(&pool, a, Currency::Diamond).await, 0);
    economy::mutate(
        &pool,
        &catalog,
        a,
        "gift-protection-one",
        Mutation::GiftItem {
            recipient_id: b,
            code: "protection".into(),
            quantity: 1,
        },
    )
    .await
    .unwrap();
    assert_eq!(quantity(&pool, a, "protection").await, 0);
    assert_eq!(quantity(&pool, b, "protection").await, 1);
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "gift-no-inventory",
            Mutation::GiftItem {
                recipient_id: b,
                code: "protection".into(),
                quantity: 1
            }
        )
        .await,
        Err(EconomyError::Inventory)
    ));
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            a,
            "reset-no-confirmation",
            Mutation::BuyItem {
                code: "reset_stats".into(),
                quantity: 1,
                confirm_reset: false,
                expected_unit_price: None,
            }
        )
        .await,
        Err(EconomyError::Invalid)
    ));
    let unbalanced:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.ledger GROUP BY operation_id,currency HAVING sum(delta)<>0)").fetch_one(&pool).await.unwrap();
    assert!(!unbalanced);
    let private = mafia_server::profiles::profile(&pool, a).await.unwrap();
    assert_eq!(private["id"], a.to_string());
    assert_eq!(private["achievements"].as_array().unwrap().len(), 13);
    let history = mafia_server::profiles::transactions(&pool, a)
        .await
        .unwrap();
    assert!(!history["transactions"].as_array().unwrap().is_empty());
    let saved: Value = sqlx::query_scalar(
        "SELECT result FROM mafia.operations WHERE owner=$1 AND request_key='buy-protection-one'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(saved["kind"], json!("buy_item"));
    pool.close().await;
}
