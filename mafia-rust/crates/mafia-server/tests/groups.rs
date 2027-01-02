use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    groups::{self, Context, Settings},
    store,
};
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeSet;
#[tokio::test]
async fn group_scope_audit_and_stale_admin_cache_cannot_grant_authority() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED owned groups PostgreSQL");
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
    let root = 11_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let deputy = root + 1;
    let outsider = root + 2;
    let chat = -root;
    for id in [root, deputy, outsider] {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("GroupFixture{id}"),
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
    let owners = BTreeSet::from([root]);
    let settings = Settings::default();
    sqlx::query(
        "INSERT INTO mafia.groups(chat_id,title,settings) VALUES ($1,'Owned group fixture',$2)",
    )
    .bind(chat)
    .bind(serde_json::json!(settings))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO mafia.group_admins(chat_id,owner,verified_at) VALUES ($1,$2,$3)")
        .bind(chat)
        .bind(outsider)
        .bind(auth::unix_now())
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        groups::list(&pool, &owners, outsider).await.unwrap()["groups"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["id"].as_str().and_then(|s| s.parse::<i64>().ok()) == Some(chat))
    );
    // A cached Telegram administrator is discovery only, never write authority.
    assert!(
        groups::get(&pool, &owners, outsider, chat, None)
            .await
            .is_err()
    );
    assert!(
        groups::patch(
            Context {
                pool: &pool,
                owners: &owners,
                actor: outsider,
                bot: None
            },
            chat,
            settings.clone(),
            "group-forged-update"
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        root,
        "group-delegate-scope",
        Request {
            reason: "Owned group delegation".into(),
            mutation: Mutation::SetAdmin {
                target: deputy,
                enabled: true,
                permissions: vec!["groups.manage".into()],
            },
        },
    )
    .await
    .unwrap();
    let mut changed = settings.clone();
    changed.night_seconds = 75;
    groups::patch(
        Context {
            pool: &pool,
            owners: &owners,
            actor: deputy,
            bot: None,
        },
        chat,
        changed.clone(),
        "group-update-one",
    )
    .await
    .unwrap();
    groups::patch(
        Context {
            pool: &pool,
            owners: &owners,
            actor: deputy,
            bot: None,
        },
        chat,
        changed.clone(),
        "group-update-one",
    )
    .await
    .unwrap();
    assert_eq!(
        groups::get(&pool, &owners, root, chat, None).await.unwrap()["settings"]["night_seconds"],
        75
    );
    assert!(
        groups::patch(
            Context {
                pool: &pool,
                owners: &owners,
                actor: deputy,
                bot: None
            },
            chat,
            settings.clone(),
            "group-update-one"
        )
        .await
        .is_err()
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mafia.admin_audit WHERE actor=$1 AND request_key='group-update-one'",
    )
    .bind(deputy)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
    assert!(
        admin::read(&pool, &owners, deputy, "users", "")
            .await
            .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        root,
        "group-revoke-scope",
        Request {
            reason: "Owned scope revocation".into(),
            mutation: Mutation::SetAdmin {
                target: deputy,
                enabled: false,
                permissions: vec![],
            },
        },
    )
    .await
    .unwrap();
    assert!(
        groups::patch(
            Context {
                pool: &pool,
                owners: &owners,
                actor: deputy,
                bot: None
            },
            chat,
            settings.clone(),
            "group-after-revoke"
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        root,
        "group-premium-set",
        Request {
            reason: "Owned premium fixture".into(),
            mutation: Mutation::SetGroup {
                chat_id: chat,
                settings,
                active: true,
                premium_until: auth::unix_now() + 86400,
            },
        },
    )
    .await
    .unwrap();
    assert_eq!(
        groups::get(&pool, &owners, root, chat, None).await.unwrap()["premium"],
        true
    );
}
