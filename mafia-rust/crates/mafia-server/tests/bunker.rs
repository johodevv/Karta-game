use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    bunker_catalog::{CardType, Catalog, Profession, Settings},
    rooms::{self, Command, Create},
    store,
};
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::collections::BTreeSet;
async fn due(pool: &PgPool, code: &str) {
    sqlx::query("UPDATE mafia.rooms SET deadline=$2,snapshot=jsonb_set(snapshot,'{deadline}',to_jsonb($2::bigint)) WHERE code=$1").bind(code).bind(auth::unix_now()-1).execute(pool).await.unwrap();
}
fn cmd(revision: u64, action: &str, target: Option<i64>, card: Option<&str>) -> Command {
    Command {
        revision,
        action: action.into(),
        target,
        card: card.map(str::to_owned),
        cave: None,
        item: None,
    }
}
#[tokio::test]
async fn bunker_catalog_rooms_private_cards_recovery_and_finalization() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED owned Bunker PostgreSQL");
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
    let base = 9_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let ids = (base..base + 5).collect::<Vec<_>>();
    let owners = BTreeSet::from([base]);
    for &id in &ids {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("BunkerFixture{id}"),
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
    let catalog = Catalog {
        revision: "owned-test-v1".into(),
        source_note: "Synthetic owned fixture, not the original deck".into(),
        scenarios: vec![mafia_server::bunker_catalog::Scenario {
            title: "Owned fixture scenario".into(),
            description: "Synthetic scenario for isolated QA".into(),
            tasks: (0..25)
                .map(|i| {
                    (
                        format!("fixture_{i}"),
                        mafia_server::bunker_catalog::Task {
                            title: format!("Scenario private task {i}"),
                            hint: format!("Scenario hint {i}"),
                        },
                    )
                })
                .collect(),
        }],
        professions: (0..25)
            .map(|i| Profession {
                code: format!("fixture_{i}"),
                name: format!("Fixture profession {i}"),
                task: format!("Fixture task {i}"),
                ability: Some(format!("Fixture ability {i}")),
                hint: Some(format!("Fixture hint {i}")),
            })
            .collect(),
        cards: ["cargo", "interest", "health", "experience", "secret"]
            .into_iter()
            .map(|code| CardType {
                code: code.into(),
                label: format!("Fixture {code}"),
                values: vec![format!("Owned {code}")],
            })
            .collect(),
        min_age: 18,
        age_values: vec![],
        max_age: 80,
    };
    assert!(catalog.valid());
    admin::mutate(
        &pool,
        &owners,
        base,
        "bunker-fixture-on",
        Request {
            reason: "Owned Bunker synthetic fixture".into(),
            mutation: Mutation::SetBunkerSettings {
                settings: Settings {
                    enabled: true,
                    reveal_seconds: 60,
                    discussion_seconds: 45,
                    vote_seconds: 45,
                    revote_seconds: 20,
                    catalog: Some(catalog),
                },
            },
        },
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
    for &id in &ids[1..4] {
        rooms::join(&pool, id, code).await.unwrap();
    }
    let r = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(r["phase"], "reveal");
    assert_eq!(r["scenario"]["title"], "Owned fixture scenario");
    assert!(r["scenario"].get("tasks").is_none());
    assert!(!r.to_string().contains("Scenario private task"));
    assert!(r.to_string().contains("Scenario hint"));
    assert_eq!(r["own_cards"].as_array().unwrap().len(), 9);
    for p in r["players"].as_array().unwrap() {
        assert_eq!(p["cards"].as_array().unwrap().len(), 1);
        assert_eq!(p["cards"][0]["code"], "profession");
    }
    assert!(rooms::get(&pool, ids[4], code).await.is_err());
    // Removing the configured catalog does not mutate a started room's version.
    admin::mutate(
        &pool,
        &owners,
        base,
        "bunker-fixture-off",
        Request {
            reason: "Restore default Bunker configuration".into(),
            mutation: Mutation::SetBunkerSettings {
                settings: Settings::default(),
            },
        },
    )
    .await
    .unwrap();
    let revision = r["revision"].as_u64().unwrap();
    for &id in &ids[..4] {
        rooms::action(&pool, id, code, cmd(revision, "reveal", None, Some("age")))
            .await
            .unwrap();
    }
    let discussion = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(discussion["phase"], "discussion");
    assert!(
        rooms::action(
            &pool,
            ids[1],
            code,
            cmd(
                discussion["revision"].as_u64().unwrap(),
                "start_vote",
                None,
                None
            )
        )
        .await
        .is_err()
    );
    rooms::action(
        &pool,
        base,
        code,
        cmd(
            discussion["revision"].as_u64().unwrap(),
            "start_vote",
            None,
            None,
        ),
    )
    .await
    .unwrap();
    let voting = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(voting["phase"], "vote");
    let snapshot: Value = sqlx::query_scalar("SELECT snapshot FROM mafia.rooms WHERE code=$1")
        .bind(code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let specialist = snapshot["missions"][0]["specialist"].as_i64().unwrap();
    let target = *ids[..4].iter().find(|&&id| id != specialist).unwrap();
    let voter = *ids[..4].iter().find(|&&id| id != target).unwrap();
    let rev = voting["revision"].as_u64().unwrap();
    assert!(
        rooms::action(&pool, target, code, cmd(rev, "vote", Some(target), None))
            .await
            .is_err()
    );
    rooms::action(&pool, voter, code, cmd(rev, "vote", Some(target), None))
        .await
        .unwrap();
    assert!(
        rooms::get(&pool, base, code)
            .await
            .unwrap()
            .get("votes")
            .is_none()
    );
    due(&pool, code).await;
    let (a, b) = tokio::join!(rooms::tick_room(&pool, code), rooms::tick_room(&pool, code));
    assert!(a.is_ok() && b.is_ok());
    let r = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(r["phase"], "reveal");
    assert_eq!(r["round"], 2);
    // Drive to a terminal result. Use the trusted snapshot only in this fixture;
    // normal clients cannot read hidden genders or the specialist ID.
    due(&pool, code).await;
    rooms::tick_room(&pool, code).await.unwrap();
    let discussion = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(discussion["phase"], "discussion");
    due(&pool, code).await;
    rooms::tick_room(&pool, code).await.unwrap();
    let v = rooms::get(&pool, base, code).await.unwrap();
    let snapshot: Value = sqlx::query_scalar("SELECT snapshot FROM mafia.rooms WHERE code=$1")
        .bind(code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let specialist = snapshot["missions"][1]["specialist"].as_i64().unwrap();
    let mut target = None;
    for (id, p) in snapshot["players"].as_object().unwrap() {
        let id = id.parse::<i64>().unwrap();
        if p["alive"] != true || id == specialist {
            continue;
        }
        let remaining = snapshot["players"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(other, p)| p["alive"] == true && other.parse::<i64>().unwrap() != id)
            .map(|(_, p)| p["packet"]["gender"].as_str().unwrap())
            .collect::<Vec<_>>();
        if remaining.contains(&"woman") && remaining.contains(&"man") {
            target = Some(id);
            break;
        }
    }
    let target = target.expect("one non-critical candidate preserves both genders");
    let voter = ids[..4]
        .iter()
        .copied()
        .find(|&id| id != target && snapshot["players"][id.to_string()]["alive"] == true)
        .unwrap();
    rooms::action(
        &pool,
        voter,
        code,
        cmd(v["revision"].as_u64().unwrap(), "vote", Some(target), None),
    )
    .await
    .unwrap();
    due(&pool, code).await;
    rooms::tick_room(&pool, code).await.unwrap();
    let end = rooms::get(&pool, base, code).await.unwrap();
    assert_eq!(end["phase"], "finished");
    assert_eq!(end["outcome"], "survived");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mafia.stat_totals WHERE owner=ANY($1) AND mode='bunker' AND played=1",
    )
    .bind(&ids[..4])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 4);
    assert!(!rooms::tick_room(&pool, code).await.unwrap());
}
