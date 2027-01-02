//! Local-only membership, broadcast, opt-out, permissions and premium fixtures.
use mafia_core::shop::Currency;
use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    broadcast, delivery, groups, store, subscriptions,
};
use serde_json::json;
use sqlx::{Row, postgres::PgPoolOptions};
use std::collections::BTreeSet;
fn req(mutation: Mutation) -> Request {
    Request {
        reason: "Owned communications fixture".into(),
        mutation,
    }
}
#[tokio::test]
async fn channel_revision_broadcast_consent_and_premium_charge_cannot_be_bypassed() {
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
    let base = 13_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let owners = BTreeSet::from([base]);
    let bot = base + 100;
    let channel = -base - 100;
    assert!(!delivery::cooling_down(&pool, bot).await.unwrap());
    delivery::pause(&pool, bot, 60).await.unwrap();
    delivery::pause(&pool, bot, 1).await.unwrap();
    let cooldown: bool = sqlx::query_scalar(
        "SELECT retry_at>now()+interval '50 seconds' FROM mafia.delivery_cooldowns WHERE bot_id=$1",
    )
    .bind(bot)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        cooldown,
        "a later short retry must not shorten the bot cooldown"
    );
    assert!(delivery::cooling_down(&pool, bot).await.unwrap());
    assert!(!delivery::cooling_down(&pool, bot + 1).await.unwrap());
    sqlx::query(
        "UPDATE mafia.delivery_cooldowns SET retry_at=now()-interval '1 second' WHERE bot_id=$1",
    )
    .bind(bot)
    .execute(&pool)
    .await
    .unwrap();
    assert!(!delivery::cooling_down(&pool, bot).await.unwrap());
    for id in base..base + 5 {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("CommunicationFixture{id}"),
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
    let set = |active| Mutation::SetRequiredChannel {
        chat_id: channel,
        title: "Owned required channel".into(),
        join_url: "https://t.me/owned_fixture_channel".into(),
        active,
    };
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 1,
            "channel-forged-admin",
            req(set(true))
        )
        .await
        .is_err()
    );
    admin::mutate(&pool, &owners, base, "channel-required-on", req(set(true)))
        .await
        .unwrap();
    assert!(subscriptions::missing(&pool, None, base + 1).await.is_err());
    let revision: i64 =
        sqlx::query_scalar("SELECT revision FROM mafia.subscription_config WHERE singleton")
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query(
        "INSERT INTO mafia.subscription_cache(owner,revision,verified_until) VALUES($1,$2,$3)",
    )
    .bind(base + 1)
    .bind(revision)
    .bind(auth::unix_now() + 100)
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        subscriptions::missing(&pool, None, base + 1)
            .await
            .unwrap()
            .is_empty()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "channel-revision-change",
        req(set(true)),
    )
    .await
    .unwrap();
    assert!(subscriptions::missing(&pool, None, base + 1).await.is_err());
    admin::mutate(
        &pool,
        &owners,
        base,
        "channel-required-off",
        req(set(false)),
    )
    .await
    .unwrap();
    assert!(
        subscriptions::missing(&pool, None, base + 1)
            .await
            .unwrap()
            .is_empty()
    );
    sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=true WHERE telegram_id=ANY($1)")
        .bind(vec![base + 1, base + 2])
        .execute(&pool)
        .await
        .unwrap();
    let c = admin::mutate(
        &pool,
        &owners,
        base,
        "broadcast-draft-one",
        req(Mutation::CreateBroadcast {
            message: "Owned fixture: no network send".into(),
            audience: "users".into(),
        }),
    )
    .await
    .unwrap()["details"]["campaign"]
        .as_i64()
        .unwrap();
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mafia.deliveries WHERE campaign_id=$1")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 0);
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 3,
            "broadcast-forged-start",
            req(Mutation::StartBroadcast { campaign: c })
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "broadcast-start-one",
        req(Mutation::StartBroadcast { campaign: c }),
    )
    .await
    .unwrap();
    for _ in 0..20 {
        broadcast::tick(&pool, bot).await.unwrap();
        let status: String = sqlx::query_scalar("SELECT status FROM mafia.broadcasts WHERE id=$1")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
        if status == "draining" {
            break;
        }
    }
    let targets:Vec<i64>=sqlx::query_scalar("SELECT chat_id FROM mafia.deliveries WHERE campaign_id=$1 AND chat_id BETWEEN $2 AND $3 ORDER BY chat_id").bind(c).bind(base).bind(base+4).fetch_all(&pool).await.unwrap();
    assert_eq!(targets, vec![base + 1, base + 2]);
    assert!(
        broadcast::may_deliver(&pool, Some(c), base + 1)
            .await
            .unwrap()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "broadcast-pause-one",
        req(Mutation::PauseBroadcast {
            campaign: c,
            paused: true,
        }),
    )
    .await
    .unwrap();
    assert!(
        !broadcast::may_deliver(&pool, Some(c), base + 1)
            .await
            .unwrap()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "broadcast-resume-one",
        req(Mutation::PauseBroadcast {
            campaign: c,
            paused: false,
        }),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=false WHERE telegram_id=$1")
        .bind(base + 1)
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        !broadcast::may_deliver(&pool, Some(c), base + 1)
            .await
            .unwrap()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "broadcast-cancel-one",
        req(Mutation::CancelBroadcast { campaign: c }),
    )
    .await
    .unwrap();
    assert!(
        !broadcast::may_deliver(&pool, Some(c), base + 2)
            .await
            .unwrap()
    );
    let mut tx = pool.begin().await.unwrap();
    let large = "🃏".repeat(9000);
    for _ in 0..2 {
        delivery::enqueue(
            &mut tx,
            bot,
            "owned-long-message",
            base,
            json!({"text":large,"reply_markup":{"inline_keyboard":[]}}),
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    let parts=sqlx::query("SELECT payload FROM mafia.deliveries WHERE bot_id=$1 AND event_key LIKE 'owned-long-message%' ORDER BY id").bind(bot).fetch_all(&pool).await.unwrap();
    assert_eq!(parts.len(), 3);
    let restored = parts
        .iter()
        .map(|r| {
            r.get::<serde_json::Value, _>("payload")["text"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect::<String>();
    assert_eq!(restored, large);
    let chat = -base;
    sqlx::query(
        "INSERT INTO mafia.groups(chat_id,title,settings) VALUES($1,'Owned premium group',$2)",
    )
    .bind(chat)
    .bind(json!(groups::Settings::default()))
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        groups::buy_premium(
            groups::Context {
                pool: &pool,
                owners: &owners,
                actor: base,
                bot: None
            },
            chat,
            "premium-fixture-one"
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "premium-fund-one",
        req(Mutation::AdjustWallet {
            target: base,
            currency: Currency::Diamond,
            delta: 20,
        }),
    )
    .await
    .unwrap();
    let (a, b) = tokio::join!(
        groups::buy_premium(
            groups::Context {
                pool: &pool,
                owners: &owners,
                actor: base,
                bot: None
            },
            chat,
            "premium-fixture-one"
        ),
        groups::buy_premium(
            groups::Context {
                pool: &pool,
                owners: &owners,
                actor: base,
                bot: None
            },
            chat,
            "premium-fixture-one"
        )
    );
    assert!(a.is_ok() && b.is_ok());
    let balance: i64 = sqlx::query_scalar(
        "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='diamond'",
    )
    .bind(base)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balance, 10);
    let until: i64 = sqlx::query_scalar("SELECT premium_until FROM mafia.groups WHERE chat_id=$1")
        .bind(chat)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!((until - auth::unix_now() - 30 * 86400).abs() < 5);
}
