//! Owned fixture: atomic delivery, consent, server price and repeat protection.
use mafia_core::shop::Currency;
use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    economy,
    rooms::{self, Create},
    store,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::collections::BTreeSet;
async fn balance(pool: &PgPool, id: i64, currency: &str) -> i64 {
    sqlx::query_scalar("SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency=$2")
        .bind(id)
        .bind(currency)
        .fetch_one(pool)
        .await
        .unwrap()
}
#[tokio::test]
async fn merchant_payment_delivery_decline_and_repeat_are_atomic() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED owned merchant PostgreSQL");
        return;
    };
    assert_eq!(
        url,
        "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231"
    );
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&url)
        .await
        .unwrap();
    store::migrate(&pool).await.unwrap();
    let base = 10_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    for id in base..base + 6 {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("TradeFixture{id}"),
                last_name: String::new(),
                username: None,
                language_code: None,
                is_bot: false,
            },
            None,
        )
        .await
        .unwrap();
    }
    let room = rooms::create(
        &pool,
        base,
        Create {
            mode: "mafia".into(),
            capacity: 5,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    for id in base + 1..base + 5 {
        rooms::join(&pool, id, code).await.unwrap();
    }
    let room_id: i64 = sqlx::query_scalar("SELECT id FROM mafia.rooms WHERE code=$1")
        .bind(code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let buyer = base + 1;
    let seller = base;
    // Synthetic offer verifies settlement independently of the tested core's
    // night-role assignment; a normal API client cannot insert this row.
    let offer:i64=sqlx::query_scalar("INSERT INTO mafia.trade_offers(room_id,seller,buyer,item_code,currency,price,expires_at) VALUES ($1,$2,$3,'protection','sc',50,$4) RETURNING id").bind(room_id).bind(seller).bind(buyer).bind(auth::unix_now()+300).fetch_one(&pool).await.unwrap();
    assert!(rooms::trade(&pool, buyer, code, offer, true).await.is_err());
    assert_eq!(balance(&pool, seller, "sc").await, 0);
    let owners = BTreeSet::from([base]);
    admin::mutate(
        &pool,
        &owners,
        base,
        "trade-fixture-fund",
        Request {
            reason: "Owned merchant fixture".into(),
            mutation: Mutation::AdjustWallet {
                target: buyer,
                currency: Currency::Sc,
                delta: 100,
            },
        },
    )
    .await
    .unwrap();
    assert!(
        rooms::trade(&pool, base + 2, code, offer, true)
            .await
            .is_err()
    );
    assert!(
        rooms::trade(&pool, base + 5, code, offer, true)
            .await
            .is_err()
    );
    let (a, b) = tokio::join!(
        rooms::trade(&pool, buyer, code, offer, true),
        rooms::trade(&pool, buyer, code, offer, true)
    );
    assert!(a.is_ok() && b.is_ok());
    assert_eq!(balance(&pool, buyer, "sc").await, 50);
    assert_eq!(balance(&pool, seller, "sc").await, 55);
    let items: i32 = sqlx::query_scalar(
        "SELECT quantity FROM mafia.inventory WHERE owner=$1 AND item_code='protection'",
    )
    .bind(buyer)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(items, 1);
    let declined:i64=sqlx::query_scalar("INSERT INTO mafia.trade_offers(room_id,seller,buyer,item_code,currency,price,expires_at) VALUES ($1,$2,$3,'rifle','diamond',1,$4) RETURNING id").bind(room_id).bind(seller).bind(buyer).bind(auth::unix_now()+300).fetch_one(&pool).await.unwrap();
    rooms::trade(&pool, buyer, code, declined, false)
        .await
        .unwrap();
    assert!(
        rooms::trade(&pool, buyer, code, declined, true)
            .await
            .is_err()
    );
    assert_eq!(balance(&pool, seller, "sc").await, 55);
    let op = format!("trade:{offer}");
    let total: i64 = sqlx::query_scalar(
        "SELECT coalesce(sum(delta),0)::bigint FROM mafia.ledger WHERE operation_id=$1",
    )
    .bind(op)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(total, 0);
    // Cleanly cancel only this owned fixture, leaving unrelated rooms alone.
    admin::mutate(
        &pool,
        &owners,
        base,
        "trade-fixture-close",
        Request {
            reason: "Owned merchant fixture end".into(),
            mutation: Mutation::CancelRoom { code: code.into() },
        },
    )
    .await
    .unwrap();
    assert!(economy::valid_request_key("trade-fixture-close"));
}
