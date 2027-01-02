//! Module switches are server-enforced; disabling new games preserves active games.
use mafia_core::catalog::Catalog;
use mafia_server::{
    admin::{self, Mutation as AdminMutation, Request},
    auth::{self, TelegramIdentity},
    couples,
    economy::{self, EconomyError, Mutation},
    features, league,
    rooms::{self, Command, Create},
    store,
};
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeSet;
fn req(mutation: AdminMutation) -> Request {
    Request {
        reason: "Owned module switch fixture".into(),
        mutation,
    }
}
#[tokio::test]
async fn switches_enforce_permissions_and_preserve_games_and_duplicate_receipts() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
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
    let base = 15_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let owners = BTreeSet::from([base]);
    for id in base..base + 8 {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("FeatureFixture{id}"),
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
    assert_eq!(
        features::list(&pool)
            .await
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        features::ALL.len()
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 1,
            "flags-forged-fixture",
            req(AdminMutation::SetFeature {
                code: "mafia".into(),
                enabled: false
            })
        )
        .await
        .is_err()
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base,
            "flags-invented-fixture",
            req(AdminMutation::SetFeature {
                code: "invented".into(),
                enabled: false
            })
        )
        .await
        .is_err()
    );
    for (flag, _) in features::ALL {
        admin::mutate(
            &pool,
            &owners,
            base,
            &format!("flags-initialize-{flag}"),
            req(AdminMutation::SetFeature {
                code: (*flag).into(),
                enabled: true,
            }),
        )
        .await
        .unwrap();
    }
    let catalog = Catalog::load().unwrap();
    economy::mutate(
        &pool,
        &catalog,
        base,
        "flags-bonus-receipt",
        Mutation::DailyBonus,
    )
    .await
    .unwrap();
    let room = rooms::create(
        &pool,
        base,
        Create {
            mode: "mafia".into(),
            capacity: 6,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    for id in base + 1..base + 5 {
        rooms::join(&pool, id, code).await.unwrap();
    }
    for (flag, _) in features::ALL {
        admin::mutate(
            &pool,
            &owners,
            base,
            &format!("flags-disable-{flag}"),
            req(AdminMutation::SetFeature {
                code: (*flag).into(),
                enabled: false,
            }),
        )
        .await
        .unwrap();
        assert!(!features::enabled(&pool, flag).await.unwrap());
    }
    assert!(matches!(
        economy::mutate(
            &pool,
            &catalog,
            base,
            "flags-new-bonus-fixture",
            Mutation::DailyBonus
        )
        .await,
        Err(EconomyError::Disabled)
    ));
    assert_eq!(
        economy::mutate(
            &pool,
            &catalog,
            base,
            "flags-bonus-receipt",
            Mutation::DailyBonus
        )
        .await
        .unwrap()["replayed"],
        true
    );
    assert!(matches!(
        couples::find(&pool, base, "flags-couples-fixture").await,
        Err(EconomyError::Disabled)
    ));
    assert!(matches!(
        league::family_create(&pool, base, "Disabled fixture").await,
        Err(EconomyError::Disabled)
    ));
    assert!(
        rooms::create(
            &pool,
            base + 6,
            Create {
                mode: "mafia".into(),
                capacity: 5,
                visibility: "private".into()
            }
        )
        .await
        .is_err()
    );
    assert!(rooms::join(&pool, base + 5, code).await.is_err());
    assert_eq!(
        rooms::get(&pool, base, code).await.unwrap()["players"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert!(
        rooms::join(&pool, base, code).await.is_ok(),
        "existing member reconnect remains available"
    );
    let active = rooms::start(&pool, base, code).await.unwrap();
    assert_eq!(active["phase"], "night");
    assert!(
        rooms::action(
            &pool,
            base,
            code,
            Command {
                revision: active["revision"].as_u64().unwrap(),
                action: "skip".into(),
                target: None,
                cave: None,
                item: None,
                card: None
            }
        )
        .await
        .is_ok(),
        "disabling new games cannot break existing actions"
    );
    for (flag, _) in features::ALL {
        admin::mutate(
            &pool,
            &owners,
            base,
            &format!("flags-enable-{flag}"),
            req(AdminMutation::SetFeature {
                code: (*flag).into(),
                enabled: true,
            }),
        )
        .await
        .unwrap();
    }
    admin::mutate(
        &pool,
        &owners,
        base,
        "flags-finish-room",
        req(AdminMutation::CancelRoom { code: code.into() }),
    )
    .await
    .unwrap();
}
