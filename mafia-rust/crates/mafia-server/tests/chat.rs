//! Owned SQL chat fixtures: audience privacy, duplicate protection and moderation.
use mafia_server::{
    admin::{self, Mutation, Request},
    auth::{self, TelegramIdentity},
    chat,
    rooms::{self, Create},
    store,
};
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeSet;
fn req(mutation: Mutation) -> Request {
    Request {
        reason: "Owned room chat fixture".into(),
        mutation,
    }
}
#[tokio::test]
async fn private_audiences_duplicates_mutes_deletion_and_feature_switches() {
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
    let base = 16_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let owners = BTreeSet::from([base]);
    for id in base..base + 8 {
        auth::login(
            &pool,
            &TelegramIdentity {
                id,
                first_name: format!("ChatFixture{id}"),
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
            capacity: 7,
            visibility: "private".into(),
        },
    )
    .await
    .unwrap();
    let code = room["code"].as_str().unwrap();
    for id in base + 1..base + 7 {
        rooms::join(&pool, id, code).await.unwrap();
    }
    let mut mafia = Vec::new();
    let mut civilians = Vec::new();
    for id in base..base + 7 {
        if rooms::get(&pool, id, code).await.unwrap()["own_side"] == "mafia" {
            mafia.push(id);
        } else {
            civilians.push(id);
        }
    }
    let message = chat::post(
        &pool,
        mafia[0],
        code,
        "chat-fixture-private-message",
        "Maxfiy QA xabari",
    )
    .await
    .unwrap();
    assert_eq!(
        chat::post(
            &pool,
            mafia[0],
            code,
            "chat-fixture-private-message",
            "Maxfiy QA xabari"
        )
        .await
        .unwrap()["replayed"],
        true
    );
    assert!(
        chat::post(
            &pool,
            mafia[0],
            code,
            "chat-fixture-private-message",
            "Boshqa xabar"
        )
        .await
        .is_err()
    );
    assert_eq!(
        chat::view(&pool, mafia[1], code).await.unwrap()["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        chat::view(&pool, civilians[0], code).await.unwrap()["messages"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(chat::view(&pool, base + 7, code).await.is_err());
    assert!(
        chat::post(
            &pool,
            civilians[0],
            code,
            "chat-fixture-civilian-night",
            "QA night"
        )
        .await
        .is_err()
    );
    let public_admin = admin::read(&pool, &owners, base, "chat", "").await.unwrap();
    assert!(
        !public_admin["data"]["messages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == message["id"]),
        "moderation list cannot leak night chat"
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 7,
            "chat-fixture-forged-mute",
            req(Mutation::SetChatMute {
                code: code.into(),
                target: civilians[0],
                muted: true
            })
        )
        .await
        .is_err()
    );
    sqlx::query("UPDATE mafia.rooms SET phase='discussion',deadline=$2,snapshot=jsonb_set(jsonb_set(snapshot,'{phase}','\"discussion\"'),'{deadline}',to_jsonb($2::bigint)) WHERE code=$1").bind(code).bind(auth::unix_now()+120).execute(&pool).await.unwrap();
    let public = chat::post(
        &pool,
        civilians[0],
        code,
        "chat-fixture-public-message",
        "Umumiy QA xabari <script>ignored</script>",
    )
    .await
    .unwrap();
    assert_eq!(
        chat::view(&pool, civilians[1], code).await.unwrap()["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        chat::post(
            &pool,
            civilians[0],
            code,
            "chat-fixture-slow-message",
            "Slow mode QA"
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "chat-fixture-mute-action",
        req(Mutation::SetChatMute {
            code: code.into(),
            target: civilians[0],
            muted: true,
        }),
    )
    .await
    .unwrap();
    assert_eq!(
        chat::view(&pool, civilians[0], code).await.unwrap()["can_send"],
        false
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "chat-fixture-delete-action",
        req(Mutation::DeleteChatMessage {
            message_id: public["id"].as_str().unwrap().parse().unwrap(),
        }),
    )
    .await
    .unwrap();
    assert_eq!(
        chat::view(&pool, civilians[1], code).await.unwrap()["messages"][0]["deleted"],
        true
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "chat-fixture-feature-disable",
        req(Mutation::SetFeature {
            code: "text_chat".into(),
            enabled: false,
        }),
    )
    .await
    .unwrap();
    assert_eq!(
        chat::view(&pool, mafia[1], code).await.unwrap()["can_send"],
        false
    );
    assert!(
        chat::post(
            &pool,
            mafia[1],
            code,
            "chat-fixture-disabled-send",
            "Disabled QA"
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "chat-fixture-feature-reset",
        req(Mutation::SetFeature {
            code: "text_chat".into(),
            enabled: true,
        }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        base,
        "chat-fixture-finish-room",
        req(Mutation::CancelRoom { code: code.into() }),
    )
    .await
    .unwrap();
}
