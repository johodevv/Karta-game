//! Real local WebSocket/SQL fixtures; only synthetic silence is transmitted.
use futures_util::{SinkExt, StreamExt};
use mafia_core::catalog::Catalog;
use mafia_server::{
    admin::{self, Mutation, Request},
    api::{self, AppState},
    auth::{self, TelegramIdentity},
    rooms::{self, Create},
    store,
    voice::Settings,
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use std::{collections::BTreeSet, sync::Arc, time::Duration};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};
type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
async fn socket(address: &str, code: &str, token: &str) -> Socket {
    let mut request = format!("ws://{address}/api/v1/rooms/{code}/voice")
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("origin", format!("http://{address}").parse().unwrap());
    let (mut socket, _) = connect_async(request).await.unwrap();
    socket
        .send(Message::Text(json!({"token":token}).to_string().into()))
        .await
        .unwrap();
    socket
}
async fn status(socket: &mut Socket) -> Value {
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            match socket.next().await.unwrap().unwrap() {
                Message::Text(text) => return serde_json::from_str(&text).unwrap(),
                Message::Ping(bytes) => socket.send(Message::Pong(bytes)).await.unwrap(),
                other => panic!("unexpected status type: {other:?}"),
            }
        }
    })
    .await
    .unwrap()
}
async fn audio(socket: &mut Socket) -> Vec<u8> {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Message::Binary(bytes) = socket.next().await.unwrap().unwrap() {
                return bytes.to_vec();
            }
        }
    })
    .await
    .unwrap()
}
fn request(mutation: Mutation) -> Request {
    Request {
        reason: "Owned voice fixture validation".into(),
        mutation,
    }
}
#[tokio::test]
async fn voice_auth_night_privacy_moderation_opt_out_and_shutdown() {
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
    let base = 14_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
    let mut tokens = Vec::new();
    for id in base..base + 8 {
        tokens.push(
            auth::login(
                &pool,
                &TelegramIdentity {
                    id,
                    first_name: format!("VoiceFixture{id}"),
                    last_name: String::new(),
                    username: None,
                    language_code: None,
                    is_bot: false,
                },
                None,
            )
            .await
            .unwrap(),
        );
    }
    let owners = BTreeSet::from([base]);
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-fixture-initialize",
        request(Mutation::SetVoiceSettings {
            settings: Settings::default(),
        }),
    )
    .await
    .unwrap();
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
        let view = rooms::get(&pool, id, code).await.unwrap();
        if view["own_side"] == "mafia" {
            mafia.push(id);
        } else {
            civilians.push(id);
        }
    }
    assert!(mafia.len() >= 2);
    assert!(!civilians.is_empty());
    let mut state = AppState::new(Arc::new(Catalog::load().unwrap()), Some(pool.clone()));
    state.rooms_enabled = true;
    state.owners = Arc::new(owners.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = tokio::spawn(async move {
        axum::serve(listener, api::router(state)).await.unwrap();
    });
    let token = |id: i64| tokens[(id - base) as usize].as_str();
    let mut cross = format!("ws://{address}/api/v1/rooms/{code}/voice")
        .into_client_request()
        .unwrap();
    cross
        .headers_mut()
        .insert("origin", "https://untrusted.invalid".parse().unwrap());
    assert!(connect_async(cross).await.is_err());
    let mut outsider = socket(&address, code, token(base + 7)).await;
    assert!(
        tokio::time::timeout(Duration::from_secs(2), outsider.next())
            .await
            .unwrap()
            .is_none_or(|m| matches!(m, Ok(Message::Close(_))))
    );
    let mut forged = socket(&address, code, &"0".repeat(64)).await;
    assert!(
        tokio::time::timeout(Duration::from_secs(2), forged.next())
            .await
            .unwrap()
            .is_none_or(|m| matches!(m, Ok(Message::Close(_))))
    );
    let mut speaker = socket(&address, code, token(mafia[0])).await;
    let mut listener = socket(&address, code, token(mafia[1])).await;
    let mut civilian = socket(&address, code, token(civilians[0])).await;
    assert_eq!(status(&mut speaker).await["channel"], "mafia");
    assert_eq!(status(&mut listener).await["channel"], "mafia");
    assert_eq!(status(&mut civilian).await["can_publish"], false);
    speaker
        .send(Message::Binary(vec![255; 1600].into()))
        .await
        .unwrap();
    let bytes = audio(&mut listener).await;
    assert_eq!(bytes.len(), 1608);
    assert_eq!(&bytes[..8], &mafia[0].to_be_bytes());
    assert!(bytes[8..].iter().all(|b| *b == 255));
    assert!(
        tokio::time::timeout(Duration::from_millis(200), civilian.next())
            .await
            .is_err(),
        "civilian must not receive Mafia night audio"
    );
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 7,
            "voice-forged-mute",
            request(Mutation::SetVoiceMute {
                code: code.into(),
                target: mafia[0],
                muted: true
            })
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-owned-mute",
        request(Mutation::SetVoiceMute {
            code: code.into(),
            target: mafia[0],
            muted: true,
        }),
    )
    .await
    .unwrap();
    speaker
        .send(Message::Binary(vec![255; 1600].into()))
        .await
        .unwrap();
    assert!(
        tokio::time::timeout(Duration::from_millis(200), listener.next())
            .await
            .is_err(),
        "muted player cannot transmit"
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-owned-unmute",
        request(Mutation::SetVoiceMute {
            code: code.into(),
            target: mafia[0],
            muted: false,
        }),
    )
    .await
    .unwrap();
    // Move a valid persisted snapshot to the public discussion phase, without a synthetic kill.
    sqlx::query("UPDATE mafia.rooms SET phase='discussion',deadline=$2,snapshot=jsonb_set(jsonb_set(snapshot,'{phase}','\"discussion\"'),'{deadline}',to_jsonb($2::bigint)) WHERE code=$1").bind(code).bind(auth::unix_now()+120).execute(&pool).await.unwrap();
    civilian
        .send(Message::Binary(vec![255; 1600].into()))
        .await
        .unwrap();
    let bytes = audio(&mut listener).await;
    assert_eq!(&bytes[..8], &civilians[0].to_be_bytes());
    let also_received = audio(&mut speaker).await;
    assert_eq!(&also_received[..8], &civilians[0].to_be_bytes());
    assert!(
        admin::mutate(
            &pool,
            &owners,
            base + 7,
            "voice-forged-settings",
            request(Mutation::SetVoiceSettings {
                settings: Settings {
                    enabled: false,
                    ..Settings::default()
                }
            })
        )
        .await
        .is_err()
    );
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-owned-disable",
        request(Mutation::SetVoiceSettings {
            settings: Settings {
                enabled: false,
                ..Settings::default()
            },
        }),
    )
    .await
    .unwrap();
    let mut disabled = socket(&address, code, token(base + 6)).await;
    assert!(
        tokio::time::timeout(Duration::from_secs(2), disabled.next())
            .await
            .unwrap()
            .is_none_or(|m| matches!(m, Ok(Message::Close(_))))
    );
    // Active connections close on their next heartbeat after the owner disables voice.
    let close = tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            match speaker.next().await {
                Some(Ok(Message::Text(_))) => continue,
                Some(Ok(Message::Close(_))) | None => break,
                _ => panic!("unexpected message after voice disable"),
            }
        }
    })
    .await;
    assert!(close.is_ok());
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-owned-reset",
        request(Mutation::SetVoiceSettings {
            settings: Settings::default(),
        }),
    )
    .await
    .unwrap();
    admin::mutate(
        &pool,
        &owners,
        base,
        "voice-finish-fixture",
        request(Mutation::CancelRoom { code: code.into() }),
    )
    .await
    .unwrap();
    server.abort();
}
