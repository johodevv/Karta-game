//! Owned local PostgreSQL only. Exercises real transactions, not an in-memory mock.
use mafia_core::catalog::Catalog;
use mafia_server::{
    auth::{self, TelegramIdentity},
    economy::{self, Mutation},
    rooms::{self, Command, Create},
    store,
};
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};

async fn due(pool: &PgPool, code: &str) {
    sqlx::query("UPDATE mafia.rooms SET deadline=$2,snapshot=jsonb_set(snapshot,'{deadline}',to_jsonb($2::bigint)) WHERE code=$1").bind(code).bind(auth::unix_now()-1).execute(pool).await.unwrap();
}
fn command(revision: u64, action: &str, target: Option<i64>) -> Command {
    Command {
        revision,
        action: action.into(),
        target,
        cave: None,
        item: None,
        card: None,
    }
}

#[tokio::test]
async fn rooms_restore_resolve_once_and_settle_balanced_rewards() {
    for (premium_at_start, offset) in [
        (None, 0),
        (Some(true), 100_000_000_000),
        (Some(false), 200_000_000_000),
    ] {
        verify_room_settlement(premium_at_start, offset).await;
    }
}

async fn verify_room_settlement(premium_at_start: Option<bool>, offset: i64) {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED local PostgreSQL rooms");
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
    let base = 5_000_000_000_000 + offset + (auth::unix_now() % 1_000_000_000) * 10;
    let ids = (base..base + 6).collect::<Vec<_>>();
    for &id in &ids {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("Room{id}"),
                last_name: String::new(),
                username: None,
                language_code: Some("uz".into()),
                is_bot: false,
            },
            None,
        )
        .await
        .unwrap();
    }
    let owner = ids[0];
    let outsider = ids[5];
    let room = rooms::create(
        &pool,
        owner,
        Create {
            mode: "mafia".into(),
            capacity: 5,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    if let Some(active) = premium_at_start {
        sqlx::query("INSERT INTO mafia.groups(chat_id,title,settings,premium_until) VALUES($1,'Owned settlement QA',$2,$3)")
            .bind(-base)
            .bind(serde_json::json!(mafia_server::groups::Settings::default()))
            .bind(if active { auth::unix_now() + 3600 } else { auth::unix_now() - 1 })
            .execute(&pool).await.unwrap();
        sqlx::query("UPDATE mafia.rooms SET group_chat_id=$2 WHERE code=$1")
            .bind(code)
            .bind(-base)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "UPDATE mafia.profiles SET selected_decoration='ruby',vip_until=$2 WHERE telegram_id=$1",
    )
    .bind(owner)
    .bind(auth::unix_now() + 300)
    .execute(&pool)
    .await
    .unwrap();
    let styled = rooms::get(&pool, owner, code).await.unwrap();
    assert_eq!(styled["players"][0]["decoration"], "ruby");
    sqlx::query("UPDATE mafia.profiles SET vip_until=0 WHERE telegram_id=$1")
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    let expired = rooms::get(&pool, owner, code).await.unwrap();
    assert_eq!(expired["players"][0]["decoration"], "ordinary");

    assert_eq!(room["phase"], "lobby");
    assert!(rooms::get(&pool, outsider, code).await.is_err());
    assert_eq!(
        rooms::list(&pool, outsider, "mafia").await.unwrap()["rooms"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["code"] == code)
            .count(),
        0
    );
    assert!(
        rooms::create(
            &pool,
            owner,
            Create {
                mode: "mafia".into(),
                capacity: 5,
                visibility: "public".into()
            }
        )
        .await
        .is_err()
    );
    let (a, b) = tokio::join!(
        rooms::join(&pool, ids[1], code),
        rooms::join(&pool, ids[1], code)
    );
    assert!(a.is_ok() && b.is_ok());
    for &id in &ids[2..5] {
        rooms::join(&pool, id, code).await.unwrap();
    }
    let r = rooms::get(&pool, owner, code).await.unwrap();
    assert_eq!(r["phase"], "night");
    let expected_multiplier = if premium_at_start == Some(true) { 2 } else { 1 };
    let stored_multiplier: i32 =
        sqlx::query_scalar("SELECT reward_multiplier FROM mafia.rooms WHERE code=$1")
            .bind(code)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored_multiplier, expected_multiplier);
    if let Some(active) = premium_at_start {
        // Expiry or a purchase during this party must not rewrite its reward quote.
        sqlx::query("UPDATE mafia.groups SET premium_until=$2 WHERE chat_id=$1")
            .bind(-base)
            .bind(if active {
                auth::unix_now() - 1
            } else {
                auth::unix_now() + 3600
            })
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(r["players"].as_array().unwrap().len(), 5);
    assert!(
        r["players"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["role"].is_null())
    );
    assert!(rooms::join(&pool, outsider, code).await.is_err());
    assert!(rooms::start(&pool, ids[1], code).await.is_err());
    assert_eq!(
        rooms::start(&pool, owner, code).await.unwrap()["revision"],
        r["revision"]
    );
    let snapshot: Value = sqlx::query_scalar("SELECT snapshot FROM mafia.rooms WHERE code=$1")
        .bind(code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let mafia = snapshot["players"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, p)| p["role"] == "mafia")
        .unwrap()
        .0
        .parse::<i64>()
        .unwrap();
    let civilian = ids[..5].iter().copied().find(|id| *id != mafia).unwrap();
    let v = rooms::get(&pool, mafia, code).await.unwrap();
    let rev = v["revision"].as_u64().unwrap();
    rooms::action(&pool, mafia, code, command(rev, "attack", Some(civilian)))
        .await
        .unwrap();
    // Fresh service call reloads from PostgreSQL; no shared Game instance exists.
    assert_eq!(
        rooms::get(&pool, mafia, code).await.unwrap()["revision"],
        rev
    );
    assert!(
        rooms::action(&pool, outsider, code, command(rev, "attack", Some(owner)))
            .await
            .is_err()
    );
    // The selected attack survives reload and consumes exactly one owned defense.
    sqlx::query("INSERT INTO mafia.inventory(owner,item_code,quantity) VALUES ($1,'protection',1) ON CONFLICT(owner,item_code) DO UPDATE SET quantity=1").bind(civilian).execute(&pool).await.unwrap();
    due(&pool, code).await;
    let (t1, t2) = tokio::join!(rooms::tick_room(&pool, code), rooms::tick_room(&pool, code));
    assert!(t1.is_ok() && t2.is_ok());
    let morning = rooms::get(&pool, owner, code).await.unwrap();
    assert_eq!(morning["phase"], "discussion");
    assert!(
        morning["players"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["alive"] == true)
    );
    let remaining: i32 = sqlx::query_scalar(
        "SELECT quantity FROM mafia.inventory WHERE owner=$1 AND item_code='protection'",
    )
    .bind(civilian)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(remaining, 0);
    assert!(!rooms::tick_room(&pool, code).await.unwrap());
    assert!(
        rooms::action(&pool, mafia, code, command(rev, "attack", Some(civilian)))
            .await
            .is_err()
    );
    due(&pool, code).await;
    rooms::tick_room(&pool, code).await.unwrap();
    let voting = rooms::get(&pool, owner, code).await.unwrap();
    let revision = voting["revision"].as_u64().unwrap();
    for &id in &ids[..5] {
        if id != mafia {
            rooms::action(&pool, id, code, command(revision, "vote", Some(mafia)))
                .await
                .unwrap();
        }
    }
    sqlx::query("UPDATE mafia.rooms SET started_at=$2 WHERE code=$1")
        .bind(code)
        .bind(auth::unix_now() - 121)
        .execute(&pool)
        .await
        .unwrap();
    due(&pool, code).await;
    let (t1, t2) = tokio::join!(rooms::tick_room(&pool, code), rooms::tick_room(&pool, code));
    assert!(t1.is_ok() && t2.is_ok());
    let end = rooms::get(&pool, owner, code).await.unwrap();
    assert_eq!(end["phase"], "finished");
    assert_eq!(end["winner"], "town");
    for &id in &ids[..5] {
        let played: i64 =
            sqlx::query_scalar("SELECT games_played FROM mafia.profiles WHERE telegram_id=$1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(played, 1);
        let balance: i64 = sqlx::query_scalar(
            "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='sc'",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            balance,
            if id == mafia {
                // Classic group participation earns 2 SC, even for the losing side.
                if premium_at_start.is_some() {
                    2 * i64::from(expected_multiplier)
                } else {
                    0
                }
            } else {
                10 * i64::from(expected_multiplier)
            }
        );
    }
    assert!(!rooms::tick_room(&pool, code).await.unwrap());
    assert_eq!(rooms::get(&pool, owner, code).await.unwrap(), end);
    let unbalanced:i64=sqlx::query_scalar("SELECT count(*) FROM (SELECT operation_id,currency FROM mafia.ledger WHERE operation_id LIKE 'room:%' GROUP BY operation_id,currency HAVING sum(delta)<>0) s").fetch_one(&pool).await.unwrap();
    assert_eq!(unbalanced, 0);
    let next = rooms::create(
        &pool,
        owner,
        Create {
            mode: "mafia".into(),
            capacity: 7,
            visibility: "public".into(),
        },
    )
    .await
    .unwrap();
    rooms::leave(&pool, owner, next["code"].as_str().unwrap())
        .await
        .unwrap();
    // Username collisions cannot silently choose the wrong transfer recipient.
    sqlx::query("UPDATE mafia.profiles SET telegram_username='ambiguous_room_test' WHERE telegram_id=ANY($1)").bind(&ids[0..2]).execute(&pool).await.unwrap();
    assert!(
        mafia_server::profiles::recipient(&pool, "@ambiguous_room_test")
            .await
            .is_err()
    );
    assert_eq!(
        mafia_server::profiles::recipient(&pool, &owner.to_string())
            .await
            .unwrap()["id"],
        owner.to_string()
    );
    // Ordinary shop mutations still work after games release their locks.
    economy::mutate(
        &pool,
        &Catalog::load().unwrap(),
        owner,
        "room-test-bonus-01",
        Mutation::DailyBonus,
    )
    .await
    .unwrap();
    assert!(
        rooms::create(
            &pool,
            owner,
            Create {
                mode: "bunker".into(),
                capacity: 4,
                visibility: "public".into()
            }
        )
        .await
        .is_err()
    );
}
