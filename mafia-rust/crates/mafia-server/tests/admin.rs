//! Owner/delegated authorization against an isolated, owned PostgreSQL fixture.
use axum::{
    body::Body,
    http::{Request as HttpRequest, StatusCode},
};
use mafia_core::{catalog::Catalog, shop::Currency};
use mafia_server::{
    admin::{self, Error, Mutation, Request, RoomSettings},
    api::{self, AppState},
    auth::{self, TelegramIdentity},
    economy, rooms, store,
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use std::{collections::BTreeSet, sync::Arc};
use tower::ServiceExt;

fn req(mutation: Mutation) -> Request {
    Request {
        reason: "Owned local verification".into(),
        mutation,
    }
}
#[tokio::test]
async fn owner_can_delegate_restrict_and_revoke_without_leaking_secrets() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED local PostgreSQL administration");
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
    let owner = 6_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let deputy = owner + 1;
    let target = owner + 2;
    let outsider = owner + 3;
    let owners = BTreeSet::from([owner]);
    let mut tokens = Vec::new();
    for id in [owner, deputy, target, outsider] {
        let token = auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("AdminFixture{id}"),
                last_name: String::new(),
                username: None,
                language_code: None,
                is_bot: false,
            },
            None,
        )
        .await
        .unwrap();
        tokens.push(token);
    }
    assert!(admin::access(&pool, &owners, owner).await.unwrap().is_owner);
    assert!(
        !admin::access(&pool, &owners, outsider)
            .await
            .unwrap()
            .is_owner
    );
    assert!(matches!(
        admin::read(&pool, &owners, outsider, "users", "").await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        admin::mutate(
            &pool,
            &owners,
            outsider,
            "forged-owner-request",
            req(Mutation::SetAdmin {
                target: outsider,
                enabled: true,
                permissions: vec!["economy.manage".into()]
            })
        )
        .await,
        Err(Error::Forbidden)
    ));
    admin::mutate(
        &pool,
        &owners,
        owner,
        "delegate-limited-admin",
        req(Mutation::SetAdmin {
            target: deputy,
            enabled: true,
            permissions: vec!["users.read".into()],
        }),
    )
    .await
    .unwrap();
    assert!(
        admin::read(&pool, &owners, deputy, "users", &target.to_string())
            .await
            .is_ok()
    );
    assert!(matches!(
        admin::read(&pool, &owners, deputy, "audit", "").await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        admin::mutate(
            &pool,
            &owners,
            deputy,
            "escalate-own-admin",
            req(Mutation::SetAdmin {
                target: deputy,
                enabled: true,
                permissions: vec!["economy.manage".into()]
            })
        )
        .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        admin::mutate(
            &pool,
            &owners,
            deputy,
            "unauthorized-grant",
            req(Mutation::AdjustWallet {
                target,
                currency: Currency::Sc,
                delta: 100
            })
        )
        .await,
        Err(Error::Forbidden)
    ));
    admin::mutate(
        &pool,
        &owners,
        owner,
        "add-economy-permission",
        req(Mutation::SetAdmin {
            target: deputy,
            enabled: true,
            permissions: vec!["users.read".into(), "economy.manage".into()],
        }),
    )
    .await
    .unwrap();
    let first = admin::mutate(
        &pool,
        &owners,
        deputy,
        "grant-wallet-once-key",
        req(Mutation::AdjustWallet {
            target,
            currency: Currency::Sc,
            delta: 500,
        }),
    )
    .await
    .unwrap();
    assert_eq!(first["replayed"], false);
    assert_eq!(
        admin::mutate(
            &pool,
            &owners,
            deputy,
            "grant-wallet-once-key",
            req(Mutation::AdjustWallet {
                target,
                currency: Currency::Sc,
                delta: 500
            })
        )
        .await
        .unwrap()["replayed"],
        true
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            deputy,
            "grant-wallet-once-key",
            req(Mutation::AdjustWallet {
                target,
                currency: Currency::Sc,
                delta: 501
            })
        )
        .await
        .is_err()
    );
    let balance: i64 =
        sqlx::query_scalar("SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='sc'")
            .bind(target)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(balance, 500);
    assert!(
        admin::mutate(
            &pool,
            &owners,
            deputy,
            "negative-wallet-test",
            req(Mutation::AdjustWallet {
                target,
                currency: Currency::Sc,
                delta: -501
            })
        )
        .await
        .is_err()
    );
    let audit:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.admin_audit WHERE actor=$1 AND request_key='negative-wallet-test'").bind(deputy).fetch_one(&pool).await.unwrap();
    assert_eq!(audit, 0);
    // Revocation takes effect even on an already logged-in bearer session.
    admin::mutate(
        &pool,
        &owners,
        owner,
        "revoke-limited-admin",
        req(Mutation::SetAdmin {
            target: deputy,
            enabled: false,
            permissions: vec![],
        }),
    )
    .await
    .unwrap();
    assert!(matches!(
        admin::read(&pool, &owners, deputy, "users", "").await,
        Err(Error::Forbidden)
    ));
    // A single granted scope still has its own usable panel; it does not imply
    // permission to list every user's personal account information.
    admin::mutate(
        &pool,
        &owners,
        owner,
        "grant-economy-only",
        req(Mutation::SetAdmin {
            target: deputy,
            enabled: true,
            permissions: vec!["economy.manage".into()],
        }),
    )
    .await
    .unwrap();
    assert!(
        admin::read(&pool, &owners, deputy, "economy", "")
            .await
            .is_ok()
    );
    assert!(matches!(
        admin::read(&pool, &owners, deputy, "users", "").await,
        Err(Error::Forbidden)
    ));
    admin::mutate(
        &pool,
        &owners,
        owner,
        "revoke-economy-again",
        req(Mutation::SetAdmin {
            target: deputy,
            enabled: false,
            permissions: vec![],
        }),
    )
    .await
    .unwrap();
    let mut state = AppState::new(Arc::new(Catalog::load().unwrap()), Some(pool.clone()));
    state.owners = Arc::new(owners.clone());
    let response = api::router(state.clone())
        .oneshot(
            HttpRequest::get("/api/v1/admin/users")
                .header("Authorization", format!("Bearer {}", tokens[1]))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response=api::router(state.clone()).oneshot(HttpRequest::post("/api/v1/admin").header("Authorization",format!("Bearer {}",tokens[3])).header("Content-Type","application/json").header("Idempotency-Key","forged-client-owner").body(Body::from(json!({"is_owner":true,"reason":"forged identity","mutation":{"kind":"adjust_wallet","target":target,"currency":"sc","delta":100}}).to_string())).unwrap()).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let read = admin::read(&pool, &owners, owner, "users", &target.to_string())
        .await
        .unwrap()
        .to_string();
    assert!(!read.contains("token_hash"));
    assert!(!read.contains(&tokens[2]));
    assert!(
        admin::mutate(
            &pool,
            &owners,
            owner,
            "invalid-admin-scope",
            req(Mutation::SetAdmin {
                target: deputy,
                enabled: true,
                permissions: vec!["owner".into()]
            })
        )
        .await
        .is_err()
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            owner,
            "cannot-ban-owner-id",
            req(Mutation::SetUserActive {
                target: owner,
                active: false
            })
        )
        .await
        .is_err()
    );
    // Moderation cannot freeze a game by making one participant unusable to settlement.
    let room = rooms::create(
        &pool,
        target,
        rooms::Create {
            mode: "mafia".into(),
            capacity: 5,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    rooms::join(&pool, outsider, code).await.unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "remove-one-participant",
        req(Mutation::RemoveFromRoom {
            code: code.into(),
            target: outsider,
        }),
    )
    .await
    .unwrap();
    let still_open = rooms::get(&pool, target, code).await.unwrap();
    assert_eq!(still_open["phase"], "lobby");
    assert_eq!(still_open["players"].as_array().unwrap().len(), 1);
    assert!(matches!(
        admin::mutate(
            &pool,
            &owners,
            owner,
            "block-active-player",
            req(Mutation::SetUserActive {
                target,
                active: false
            })
        )
        .await,
        Err(Error::ActiveGame)
    ));
    admin::mutate(
        &pool,
        &owners,
        owner,
        "cancel-owned-fixture",
        req(Mutation::CancelRoom { code: code.into() }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "block-finished-user",
        req(Mutation::SetUserActive {
            target,
            active: false,
        }),
    )
    .await
    .unwrap();
    assert!(auth::actor(&pool, &tokens[2]).await.is_err());
    admin::mutate(
        &pool,
        &owners,
        owner,
        "unblock-finished-user",
        req(Mutation::SetUserActive {
            target,
            active: true,
        }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "set-inventory-fixture",
        req(Mutation::AdjustInventory {
            target,
            code: "protection".into(),
            delta: 2,
        }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "set-vip-fixture-key",
        req(Mutation::SetVip {
            target,
            until: auth::unix_now() + 86400,
            permanent: false,
        }),
    )
    .await
    .unwrap();
    // Administrative shop changes alter the actual server quote, not just its UI.
    admin::mutate(
        &pool,
        &owners,
        owner,
        "price-helmet-fixture",
        req(Mutation::SetProduct {
            code: "helmet".into(),
            price: 3,
            enabled: true,
        }),
    )
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        economy::product_quote(&mut tx, "helmet").await.unwrap(),
        (Currency::Diamond, 3)
    );
    tx.rollback().await.unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "close-helmet-fixture",
        req(Mutation::SetProduct {
            code: "helmet".into(),
            price: 3,
            enabled: false,
        }),
    )
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(economy::product_quote(&mut tx, "helmet").await.is_err());
    tx.rollback().await.unwrap();
    admin::mutate(
        &pool,
        &owners,
        owner,
        "reset-helmet-fixture",
        req(Mutation::SetProduct {
            code: "helmet".into(),
            price: 1,
            enabled: true,
        }),
    )
    .await
    .unwrap();
    let settings = RoomSettings {
        registration_open: false,
        ..RoomSettings::default()
    };
    admin::mutate(
        &pool,
        &owners,
        owner,
        "close-registrations",
        req(Mutation::SetRoomSettings { settings }),
    )
    .await
    .unwrap();
    assert!(
        rooms::create(
            &pool,
            target,
            rooms::Create {
                mode: "mafia".into(),
                capacity: 5,
                visibility: "public".into()
            }
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        owner,
        "restore-registration",
        req(Mutation::SetRoomSettings {
            settings: RoomSettings::default(),
        }),
    )
    .await
    .unwrap();
    let immutable = sqlx::query("UPDATE mafia.admin_audit SET reason='changed' WHERE actor=$1")
        .bind(owner)
        .execute(&pool)
        .await;
    assert!(immutable.is_err());
    let data: Value = admin::read(&pool, &owners, owner, "audit", "")
        .await
        .unwrap();
    assert!(
        data["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["action"] == "cancel_room")
    );
    assert!(admin::owner_ids("1, 2,1").unwrap().len() == 2);
    assert!(admin::owner_ids("-1").is_err());
    assert!(admin::owner_ids("bad").is_err());
}
