//! Ovozli stol vositachisi (TURN, Cloudflare Realtime): mobil internetda telefonlar bir-birini
//! to'g'ridan-to'g'ri topa olmaydi, ovoz shu orqali o'tadi. U ham shifrlangan ovozni ocholmaydi.
//!
//! Kalit faqat serverda (`TURN_KEY_ID`, `TURN_KEY_SECRET`). O'yinchiga bir kunlik vaqtinchalik ruxsat
//! beriladi. U oldindan olib qo'yiladi: suhbatga kirayotgan odam Cloudflare javobini kutmaydi.

use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::json;

const API: &str = "https://rtc.live.cloudflare.com";
const TTL: Duration = Duration::from_secs(24 * 3600);
const REFRESH: Duration = Duration::from_secs(4 * 3600);
/// Bundan eski ruxsat berilmaydi: suhbat o'rtasida tugab qolardi.
const USABLE: Duration = Duration::from_secs(18 * 3600);
const RETRY: Duration = Duration::from_secs(60);
const RETRY_MAX: Duration = Duration::from_secs(15 * 60);

#[derive(Clone)]
pub struct RelayConfig {
    pub key: String,
    pub secret: String,
    /// Bo'sh bo'lsa Cloudflare; testda soxta server.
    pub api: Option<String>,
}

impl std::fmt::Debug for RelayConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RelayConfig(..)")
    }
}

/// Brauzerning `RTCIceServer` ko'rinishi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IceServer {
    pub urls: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    ice_servers: Vec<IceServer>,
}

pub struct Relay {
    http: reqwest::Client,
    url: String,
    secret: String,
    now: Mutex<Option<(Instant, Vec<IceServer>)>>,
}

impl Relay {
    pub fn start(config: RelayConfig) -> Arc<Relay> {
        let api = config.api.as_deref().unwrap_or(API).trim_end_matches('/');
        let relay = Arc::new(Relay {
            http: reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("HTTP mijoz"),
            url: format!("{api}/v1/turn/keys/{}/credentials/generate-ice-servers", config.key),
            secret: config.secret,
            now: Mutex::default(),
        });
        tokio::spawn(keep_fresh(Arc::downgrade(&relay)));
        relay
    }

    /// Hozir berilishi mumkin bo'lgan ulanish manzillari.
    pub fn servers(&self) -> Option<Vec<IceServer>> {
        let now = self.now.lock().expect("qulf");
        now.as_ref().filter(|(at, _)| at.elapsed() < USABLE).map(|(_, list)| list.clone())
    }

    async fn renew(&self) -> Result<(), String> {
        // Xato matnida manzil (kalit raqami) ko'rinmasin.
        let plain = |e: reqwest::Error| e.without_url().to_string();
        let answer = self
            .http
            .post(&self.url)
            .bearer_auth(&self.secret)
            .json(&json!({ "ttl": TTL.as_secs() }))
            .send()
            .await
            .map_err(plain)?;
        if !answer.status().is_success() {
            return Err(format!("javob {}", answer.status().as_u16()));
        }
        let list = chosen(answer.json::<Answer>().await.map_err(plain)?.ice_servers);
        if !list.iter().any(|s| s.credential.is_some()) {
            return Err("vositachi manzili kelmadi".into());
        }
        *self.now.lock().expect("qulf") = Some((Instant::now(), list));
        Ok(())
    }
}

/// Uchta yo'l yetadi: odatdagi UDP, UDP yopiq bo'lsa TCP va oddiy saytdek ko'rinadigan TLS. Qolganlari
/// telefonni ortiqcha band qiladi.
fn chosen(list: Vec<IceServer>) -> Vec<IceServer> {
    const WANT: [&str; 3] = [":3478?transport=udp", ":80?transport=tcp", ":443?transport=tcp"];
    list.into_iter()
        .map(|mut s| {
            s.urls.retain(|u| ["stun:", "turn:", "turns:"].iter().any(|p| u.starts_with(p)));
            if s.credential.is_some() && s.urls.iter().any(|u| WANT.iter().any(|w| u.ends_with(w))) {
                s.urls.retain(|u| WANT.iter().any(|w| u.ends_with(w)));
            }
            s
        })
        .filter(|s| !s.urls.is_empty())
        .collect()
}

async fn keep_fresh(relay: Weak<Relay>) {
    let mut retry = RETRY;
    loop {
        let Some(r) = relay.upgrade() else { return };
        let wait = match r.renew().await {
            Ok(()) => {
                tracing::info!("ovoz vositachisi tayyor");
                retry = RETRY;
                REFRESH
            }
            Err(e) => {
                tracing::warn!(error = %e, "ovoz vositachisidan ruxsat olinmadi");
                let wait = retry;
                retry = (retry * 2).min(RETRY_MAX);
                wait
            }
        };
        drop(r);
        tokio::time::sleep(wait).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_ways_are_enough() {
        // Hujjatdagi javob.
        let text = r#"{"iceServers":[
            {"urls":["stun:stun.cloudflare.com:3478","stun:stun.cloudflare.com:443"]},
            {"urls":["turn:turn.cloudflare.com:3478?transport=udp","turn:turn.cloudflare.com:3478?transport=tcp",
              "turns:turn.cloudflare.com:5349?transport=tcp","turn:turn.cloudflare.com:443?transport=udp",
              "turn:turn.cloudflare.com:80?transport=tcp","turns:turn.cloudflare.com:443?transport=tcp"],
             "username":"u","credential":"c"}]}"#;
        let list = chosen(serde_json::from_str::<Answer>(text).unwrap().ice_servers);
        assert_eq!(list[0].urls.len(), 2);
        assert_eq!(
            list[1].urls,
            [
                "turn:turn.cloudflare.com:3478?transport=udp",
                "turn:turn.cloudflare.com:80?transport=tcp",
                "turns:turn.cloudflare.com:443?transport=tcp"
            ]
        );
        // Manzillar o'zgarsa ham vositachisiz qolmaymiz, begona manzil esa o'tmaydi.
        let other =
            |u: &str| IceServer { urls: vec![u.into()], username: Some("u".into()), credential: Some("c".into()) };
        assert_eq!(chosen(vec![other("turn:x:9000")]).len(), 1);
        assert!(chosen(vec![other("https://x")]).is_empty());
    }
}
