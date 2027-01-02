//! No real Stars, Telegram network, or production wallet is used by this test.
use mafia_server::{
    auth::{self, TelegramIdentity},
    payments::{self, Receipt},
    store,
};
use sqlx::postgres::PgPoolOptions;

#[tokio::test]
async fn successful_payment_is_bound_to_order_payer_amount_and_unique_charge() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED local PostgreSQL Stars");
        return;
    };
    assert_eq!(
        url,
        "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231"
    );
    let pool = PgPoolOptions::new()
        .max_connections(6)
        .connect(&url)
        .await
        .unwrap();
    store::migrate(&pool).await.unwrap();
    let a = 7_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let b = a + 1;
    for id in [a, b] {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("PaymentFixture{id}"),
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
    assert!(payments::prepare(&pool, a, "free_diamonds").await.is_err());
    let order = payments::prepare(&pool, a, "diamond_5").await.unwrap();
    assert_eq!(order["invoice"]["currency"], "XTR");
    assert_eq!(order["invoice"]["prices"][0]["amount"], 35);
    let payload = order["invoice"]["payload"].as_str().unwrap();
    let id = order["id"].as_str().unwrap();
    assert!(
        !payments::checkout(&pool, a, payload, "XTR", 35)
            .await
            .unwrap()
    );
    sqlx::query("UPDATE mafia.payment_orders SET invoice_url='https://t.me/owned-local-fixture' WHERE id=$1").bind(id).execute(&pool).await.unwrap();
    assert!(
        payments::checkout(&pool, a, payload, "XTR", 35)
            .await
            .unwrap()
    );
    assert!(
        !payments::checkout(&pool, b, payload, "XTR", 35)
            .await
            .unwrap()
    );
    assert!(
        !payments::checkout(&pool, a, payload, "USD", 35)
            .await
            .unwrap()
    );
    assert!(
        !payments::checkout(&pool, a, payload, "XTR", 1)
            .await
            .unwrap()
    );
    assert!(payments::status(&pool, b, id).await.is_err());
    assert_eq!(
        payments::status(&pool, a, id).await.unwrap()["status"],
        "created"
    );
    let receipt = Receipt {
        currency: "XTR".into(),
        total_amount: 35,
        invoice_payload: payload.into(),
        telegram_payment_charge_id: format!("owned-charge-{a}"),
    };
    assert!(payments::fulfill(&pool, b, &receipt).await.is_err());
    let (x, y) = tokio::join!(
        payments::fulfill(&pool, a, &receipt),
        payments::fulfill(&pool, a, &receipt)
    );
    let x = x.unwrap();
    let y = y.unwrap();
    assert_ne!(x["replayed"], y["replayed"]);
    let balance: i64 = sqlx::query_scalar(
        "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='diamond'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balance, 5);
    assert!(
        !payments::checkout(&pool, a, payload, "XTR", 35)
            .await
            .unwrap()
    );
    assert_eq!(
        payments::status(&pool, a, id).await.unwrap()["status"],
        "paid"
    );
    let owners = std::collections::BTreeSet::from([a]);
    let request = || mafia_server::admin::Request {
        reason: "Owned offline refund fixture".into(),
        mutation: mafia_server::admin::Mutation::RequestRefund {
            order_id: id.into(),
        },
    };
    assert!(
        mafia_server::admin::mutate(&pool, &owners, b, "refund-unauthorized", request())
            .await
            .is_err()
    );
    assert!(
        mafia_server::refunds::confirm(&pool, a, &receipt)
            .await
            .is_err()
    );
    let room = mafia_server::rooms::create(
        &pool,
        a,
        mafia_server::rooms::Create {
            mode: "mafia".into(),
            capacity: 5,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    assert!(
        mafia_server::admin::mutate(&pool, &owners, a, "refund-during-game", request())
            .await
            .is_err()
    );
    mafia_server::admin::mutate(
        &pool,
        &owners,
        a,
        "refund-close-fixture",
        mafia_server::admin::Request {
            reason: "Owned refund room cleanup".into(),
            mutation: mafia_server::admin::Mutation::CancelRoom {
                code: room["code"].as_str().unwrap().into(),
            },
        },
    )
    .await
    .unwrap();
    // Simulate already spent currency using the audited economy path.
    for (key, delta) in [("refund-spent-fixture", -5), ("refund-return-fixture", 5)] {
        mafia_server::admin::mutate(
            &pool,
            &owners,
            a,
            key,
            mafia_server::admin::Request {
                reason: "Owned refund balance fixture".into(),
                mutation: mafia_server::admin::Mutation::AdjustWallet {
                    target: a,
                    currency: mafia_core::shop::Currency::Diamond,
                    delta,
                },
            },
        )
        .await
        .unwrap();
        if delta < 0 {
            assert!(
                mafia_server::admin::mutate(&pool, &owners, a, "refund-spent-request", request())
                    .await
                    .is_err()
            );
        }
    }
    let first = mafia_server::admin::mutate(&pool, &owners, a, "refund-request-first", request())
        .await
        .unwrap();
    assert!(!first.is_null());
    mafia_server::admin::mutate(&pool, &owners, a, "refund-request-again", request())
        .await
        .unwrap();
    let reserved: i64 = sqlx::query_scalar(
        "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='diamond'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reserved, 0);
    let bot = mafia_server::telegram::Telegram::new("9000001:offline-fixture-only".into()).unwrap();
    mafia_server::refunds::tick(&pool, &bot, false)
        .await
        .unwrap();
    let queued: String =
        sqlx::query_scalar("SELECT status FROM mafia.refund_requests WHERE order_id=$1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(queued, "queued");
    let bad = Receipt {
        telegram_payment_charge_id: "forged-refund-charge".into(),
        currency: receipt.currency.clone(),
        total_amount: receipt.total_amount,
        invoice_payload: receipt.invoice_payload.clone(),
    };
    assert!(
        mafia_server::refunds::confirm(&pool, a, &bad)
            .await
            .is_err()
    );
    let (r1, r2) = tokio::join!(
        mafia_server::refunds::confirm(&pool, a, &receipt),
        mafia_server::refunds::confirm(&pool, a, &receipt)
    );
    assert!(r1.is_ok() && r2.is_ok());
    assert_eq!(
        payments::status(&pool, a, id).await.unwrap()["status"],
        "refunded"
    );
    let other = payments::prepare(&pool, a, "diamond_5").await.unwrap();
    let second = Receipt {
        invoice_payload: other["invoice"]["payload"].as_str().unwrap().into(),
        ..receipt
    };
    assert!(payments::fulfill(&pool, a, &second).await.is_err());
    let balance: i64 = sqlx::query_scalar(
        "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='diamond'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balance, 0);
    let order = payments::prepare(&pool, b, "sc_600").await.unwrap();
    sqlx::query("UPDATE mafia.profiles SET active=false WHERE telegram_id=$1")
        .bind(b)
        .execute(&pool)
        .await
        .unwrap();
    let receipt = Receipt {
        currency: "XTR".into(),
        total_amount: 7,
        invoice_payload: order["invoice"]["payload"].as_str().unwrap().into(),
        telegram_payment_charge_id: format!("owned-blocked-charge-{b}"),
    };
    payments::fulfill(&pool, b, &receipt).await.unwrap();
    let balance: i64 =
        sqlx::query_scalar("SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='sc'")
            .bind(b)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(balance, 600);
    let active: bool = sqlx::query_scalar("SELECT active FROM mafia.profiles WHERE telegram_id=$1")
        .bind(b)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!active);
    let unbalanced:i64=sqlx::query_scalar("SELECT count(*) FROM (SELECT operation_id,currency FROM mafia.ledger WHERE operation_id LIKE 'stars:%' GROUP BY operation_id,currency HAVING sum(delta)<>0) t").fetch_one(&pool).await.unwrap();
    assert_eq!(unbalanced, 0);
}
