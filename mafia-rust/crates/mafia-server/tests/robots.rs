//! Complete local practice flow with captured Bunker data and persistent virtual turns.
use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    bunker_catalog, robots,
    rooms::{self, Command, Create},
    store,
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeSet;
fn req(mutation: Mutation) -> Request {
    Request {
        reason: "Owned virtual participant fixture".into(),
        mutation,
    }
}
fn reveal(revision: u64, card: &str) -> Command {
    Command {
        revision,
        action: "reveal".into(),
        target: None,
        cave: None,
        item: None,
        card: Some(card.into()),
    }
}
#[tokio::test]
async fn captured_bunker_practice_completes_without_money_or_stat_changes() {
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
    let base = 17_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let owners = BTreeSet::from([base]);
    let actor_id = base.to_string();
    let identity = |id| TelegramIdentity {
        id,
        first_name: format!("RobotFixture{id}"),
        last_name: String::new(),
        username: None,
        language_code: None,
        is_bot: false,
    };
    auth::login(&pool, &identity(base), None).await.unwrap();
    auth::login(&pool, &identity(base + 1), None).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    let previous = bunker_catalog::read(&mut tx).await.unwrap();
    tx.commit().await.unwrap();
    let config = bunker_catalog::Settings {
        enabled: true,
        catalog: Some(bunker_catalog::observed_catalog().unwrap()),
        reveal_seconds: 35,
        discussion_seconds: 45,
        vote_seconds: 35,
        revote_seconds: 20,
    };
    admin::mutate(
        &pool,
        &owners,
        base,
        "robots-fixture-catalog",
        req(Mutation::SetBunkerSettings { settings: config }),
    )
    .await
    .unwrap();
    let room = rooms::create(
        &pool,
        base,
        Create {
            mode: "bunker".into(),
            capacity: 4,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    assert!(
        robots::add(&pool, base + 1, code, 1, "robots-fixture-forged")
            .await
            .is_err()
    );
    assert!(
        robots::add(&pool, base, code, 11, "robots-fixture-too-many")
            .await
            .is_err()
    );
    let room = robots::add(&pool, base, code, 3, "robots-fixture-add-three")
        .await
        .unwrap();
    assert_eq!(room["phase"], "reveal");
    assert_eq!(room["practice"], true);
    assert_eq!(room["players"].as_array().unwrap().len(), 4);
    robots::add(&pool, base, code, 3, "robots-fixture-add-three")
        .await
        .unwrap();
    let own_cards = room["own_cards"].as_array().unwrap();
    assert_eq!(own_cards.len(), 9);
    let robot = room["players"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|p| {
            let id = p["id"].as_str()?.parse::<i64>().ok()?;
            (id != base).then_some(id)
        })
        .unwrap();
    assert!(
        auth::login(&pool, &identity(robot), None).await.is_err(),
        "virtual identities can never create Telegram sessions"
    );
    for _ in 0..30 {
        let view = rooms::get(&pool, base, code).await.unwrap();
        let phase = view["phase"].as_str().unwrap();
        if ["finished", "cancelled"].contains(&phase) {
            break;
        }
        if phase == "reveal" && view["can_reveal"] == true {
            let card = view["own_cards"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["revealed"] == false)
                .unwrap()["code"]
                .as_str()
                .unwrap();
            rooms::action(
                &pool,
                base,
                code,
                reveal(view["revision"].as_u64().unwrap(), card),
            )
            .await
            .unwrap();
        }
        for _ in 0..30 {
            if !robots::tick_room(&pool, code).await.unwrap() {
                break;
            }
        }
        let view = rooms::get(&pool, base, code).await.unwrap();
        if view["phase"] == "vote" || view["phase"] == "revote" {
            let target = view["players"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"].as_str() != Some(actor_id.as_str()) && p["alive"] == true)
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .parse()
                .unwrap();
            if view["players"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"].as_str() == Some(actor_id.as_str()) && p["alive"] == true)
            {
                let _ = rooms::action(
                    &pool,
                    base,
                    code,
                    Command {
                        revision: view["revision"].as_u64().unwrap(),
                        action: "vote".into(),
                        target: Some(target),
                        cave: None,
                        item: None,
                        card: None,
                    },
                )
                .await;
            }
        }
        if !["finished", "cancelled"].contains(&view["phase"].as_str().unwrap_or("")) {
            sqlx::query("UPDATE mafia.rooms SET deadline=$2,snapshot=jsonb_set(snapshot,'{deadline}',to_jsonb($2::bigint)) WHERE code=$1").bind(code).bind(auth::unix_now()-1).execute(&pool).await.unwrap();
            for _ in 0..100 {
                if !rooms::tick_room(&pool, code).await.unwrap() {
                    break;
                }
                let now = rooms::get(&pool, base, code).await.unwrap();
                if now["phase"] != view["phase"] {
                    break;
                }
            }
        }
    }
    let final_room = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(final_room["phase"], "finished");
    let profile:Value=sqlx::query_scalar("SELECT jsonb_build_object('games',games_played,'wins',games_won,'xp',xp,'honor',honor) FROM mafia.profiles WHERE telegram_id=$1").bind(base).fetch_one(&pool).await.unwrap();
    assert_eq!(profile, json!({"games":0,"wins":0,"xp":0,"honor":0}));
    let balance: i64 = sqlx::query_scalar(
        "SELECT coalesce(sum(balance),0)::bigint FROM mafia.accounts WHERE owner=$1",
    )
    .bind(base)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balance, 0);
    let count:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.room_members WHERE room_id=(SELECT id FROM mafia.rooms WHERE code=$1) AND active").bind(code).fetch_one(&pool).await.unwrap();
    assert_eq!(count, 0);
    admin::mutate(
        &pool,
        &owners,
        base,
        "robots-fixture-restore-catalog",
        req(Mutation::SetBunkerSettings { settings: previous }),
    )
    .await
    .unwrap();
}
