//! End-to-end social invariants in the isolated, owned PostgreSQL database.
use mafia_core::shop::Currency;
use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    couples, league,
    settings::Social,
    store,
};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::collections::BTreeSet;

fn req(mutation: Mutation) -> Request {
    Request {
        reason: "Owned social integration fixture".into(),
        mutation,
    }
}
async fn wallet(pool: &PgPool, id: i64, c: &str) -> i64 {
    sqlx::query_scalar("SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency=$2")
        .bind(id)
        .bind(c)
        .fetch_one(pool)
        .await
        .unwrap()
}
async fn result(pool: &PgPool, owner: i64, won: bool, ended: Option<i64>) -> i64 {
    let code = hex::encode(rand::random::<[u8; 4]>()).to_uppercase();
    let room:i64=sqlx::query_scalar("INSERT INTO mafia.rooms(code,owner,mode,capacity,visibility,phase,snapshot,settled) VALUES ($1,$2,'mafia',5,'private','finished','{}',true) RETURNING id").bind(code).bind(owner).fetch_one(pool).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    mafia_server::economy::lock_owners(&mut tx, [owner])
        .await
        .unwrap();
    league::record(&mut tx, room, owner, "mafia", won, true)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    if let Some(at) = ended {
        sqlx::query("UPDATE mafia.game_results SET finished_at=$3 WHERE room_id=$1 AND owner=$2")
            .bind(room)
            .bind(owner)
            .bind(at)
            .execute(pool)
            .await
            .unwrap();
    }
    room
}
#[tokio::test]
async fn couples_quota_consent_and_races_and_league_rewards_are_persistent() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED owned social PostgreSQL");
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
    let a = 8_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 100;
    let b = a + 1;
    let c = a + 2;
    let d = a + 3;
    let owners = BTreeSet::from([a]);
    for id in [a, b, c, d] {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("SocialFixture{id}"),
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
    admin::mutate(
        &pool,
        &owners,
        a,
        "social-default-fixture",
        req(Mutation::SetSocialSettings {
            settings: Social::default(),
        }),
    )
    .await
    .unwrap();
    assert!(
        couples::find(&pool, a, "search-not-opted-in")
            .await
            .is_err()
    );
    sqlx::query("UPDATE mafia.profiles SET couple_opt_in=true WHERE telegram_id=ANY($1)")
        .bind(vec![a, b, c])
        .execute(&pool)
        .await
        .unwrap();
    let v = couples::find(&pool, a, "couple-search-one").await.unwrap();
    assert_eq!(v["free_remaining"], 2);
    assert!(v["candidates"].as_array().unwrap().iter().all(|p| {
        p["id"]
            .as_str()
            .and_then(|v| v.parse::<i64>().ok())
            .is_some_and(|id| id != d && id != a)
    }));
    couples::find(&pool, a, "couple-search-one").await.unwrap();
    assert_eq!(couples::view(&pool, a).await.unwrap()["free_remaining"], 2);
    couples::find(&pool, a, "couple-search-two").await.unwrap();
    couples::find(&pool, a, "couple-search-three")
        .await
        .unwrap();
    assert!(couples::find(&pool, a, "couple-search-paid").await.is_err());
    admin::mutate(
        &pool,
        &owners,
        a,
        "one-diamond-search",
        req(Mutation::AdjustWallet {
            target: a,
            currency: Currency::Diamond,
            delta: 1,
        }),
    )
    .await
    .unwrap();
    let (x, y) = tokio::join!(
        couples::find(&pool, a, "couple-search-paid"),
        couples::find(&pool, a, "couple-search-paid")
    );
    assert!(x.is_ok() && y.is_ok());
    assert_eq!(wallet(&pool, a, "diamond").await, 0);
    // Fix the candidates for deterministic consent/race testing; search ordering
    // itself is randomized, while all access/consent checks remain real.
    for sender in [a, c] {
        sqlx::query("INSERT INTO mafia.couple_candidates(owner,target,expires_at) VALUES ($1,$2,$3) ON CONFLICT(owner,target) DO UPDATE SET expires_at=excluded.expires_at").bind(sender).bind(b).bind(auth::unix_now()+1000).execute(&pool).await.unwrap();
    }
    assert!(couples::request(&pool, a, d).await.is_err());
    let first = couples::request(&pool, a, b).await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse::<i64>()
        .unwrap();
    let second = couples::request(&pool, c, b).await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse::<i64>()
        .unwrap();
    assert!(couples::accept(&pool, d, first).await.is_err());
    assert!(
        couples::view(&pool, a).await.unwrap()["requests"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let (x, y) = tokio::join!(
        couples::accept(&pool, b, first),
        couples::accept(&pool, b, second)
    );
    assert_ne!(x.is_ok(), y.is_ok());
    let partner = couples::view(&pool, b).await.unwrap()["partner"]["id"]
        .as_str()
        .unwrap()
        .parse::<i64>()
        .unwrap();
    assert!([a, c].contains(&partner));
    let members:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.couple_members WHERE couple_id=(SELECT couple_id FROM mafia.couple_members WHERE owner=$1)").bind(b).fetch_one(&pool).await.unwrap();
    assert_eq!(members, 2);
    admin::mutate(
        &pool,
        &owners,
        a,
        "end-test-couple-key",
        req(Mutation::EndCouple { target: b }),
    )
    .await
    .unwrap();
    assert!(couples::view(&pool, b).await.unwrap()["partner"].is_null());
    // Family points attach to the family present at the time of the result.
    let f1 = league::family_create(&pool, a, &format!("F{a}"))
        .await
        .unwrap();
    league::family_join(&pool, b, f1).await.unwrap();
    for _ in 0..5 {
        result(&pool, a, true, None).await;
    }
    assert_eq!(
        league::view(&pool, a, "families", "").await.unwrap()["family"]["points"],
        5
    );
    let (x, y) = tokio::join!(
        league::claim(&pool, a, "games_3"),
        league::claim(&pool, a, "games_3")
    );
    assert_ne!(x.is_ok(), y.is_ok());
    assert_eq!(wallet(&pool, a, "sc").await, 10);
    league::claim(&pool, a, "games_5").await.unwrap();
    assert_eq!(wallet(&pool, a, "sc").await, 25);
    assert!(league::claim(&pool, a, "wins_10").await.is_err());
    assert!(league::claim(&pool, a, "days_15").await.is_err());
    league::family_leave(&pool, a).await.unwrap();
    let f2 = league::family_create(&pool, a, &format!("G{a}"))
        .await
        .unwrap();
    assert_eq!(
        league::view(&pool, a, "families", "").await.unwrap()["family"]["points"],
        0
    );
    assert_eq!(
        league::view(&pool, b, "families", "").await.unwrap()["family"]["points"],
        5
    );
    let successor: i64 = sqlx::query_scalar("SELECT owner FROM mafia.families WHERE id=$1")
        .bind(f1)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(successor, b);
    admin::mutate(
        &pool,
        &owners,
        a,
        "rename-family-test",
        req(Mutation::RenameFamily {
            family_id: f2,
            name: format!("R{a}"),
        }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        a,
        "close-family-test",
        req(Mutation::CloseFamily { family_id: f2 }),
    )
    .await
    .unwrap();
    assert!(league::view(&pool, a, "families", "").await.unwrap()["family"].is_null());
    assert!(
        league::select_decoration(&pool, a, "phoenix")
            .await
            .is_err()
    );
    league::select_decoration(&pool, a, "ordinary")
        .await
        .unwrap();
    // A fresh referral pays once even when the same Telegram account logs in again.
    let friend = a + 10;
    let identity = TelegramIdentity {
        id: friend,
        first_name: "Referred fixture".into(),
        last_name: String::new(),
        username: None,
        language_code: None,
        is_bot: false,
    };
    auth::login(&pool, &identity, Some(a)).await.unwrap();
    auth::login(&pool, &identity, Some(a)).await.unwrap();
    assert_eq!(wallet(&pool, a, "sc").await, 50);
    for _ in 0..3 {
        result(&pool, friend, false, None).await;
    }
    assert_eq!(
        league::view(&pool, a, "referrals", "").await.unwrap()["active_friends"],
        1
    );
    // Choose a clean closed week, so the suite remains repeatable without deleting history.
    let week:i64=sqlx::query_scalar("SELECT w FROM generate_series((extract(epoch FROM (date_trunc('week',now() AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint)-604800,(extract(epoch FROM (date_trunc('week',now() AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint)-604800*100,-604800) w WHERE NOT EXISTS(SELECT 1 FROM mafia.weekly_payouts p WHERE p.week_start=w) AND NOT EXISTS(SELECT 1 FROM mafia.game_results r WHERE r.finished_at>=w AND r.finished_at<w+604800) LIMIT 1").fetch_one(&pool).await.unwrap();
    result(&pool, c, true, Some(week + 100)).await;
    result(&pool, d, true, Some(week + 200)).await;
    result(&pool, d, false, Some(week + 300)).await;
    let (x, y) = tokio::join!(league::pay_week(&pool, week), league::pay_week(&pool, week));
    assert!(x.is_ok() && y.is_ok());
    assert_eq!(wallet(&pool, c, "sc").await, 150);
    assert_eq!(wallet(&pool, d, "sc").await, 100);
    let unbalanced:i64=sqlx::query_scalar("SELECT count(*) FROM (SELECT operation_id,currency FROM mafia.ledger GROUP BY operation_id,currency HAVING sum(delta)<>0) t").fetch_one(&pool).await.unwrap();
    assert_eq!(unbalanced, 0);
    let settings: Value = json!(Social::default());
    assert_eq!(settings["couple_free_searches"], 3);
}
