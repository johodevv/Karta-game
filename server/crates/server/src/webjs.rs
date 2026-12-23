//! Telegram'ning Mini App skripti (`telegram-web-app.js`) bizning serverdan beriladi.
//!
//! Sahifa shu skriptni kutib turadi. U `telegram.org` dan olinsa, o'sha sayt sekin yoki yopiq
//! tarmoqda (Telegram'ning o'zi proksi orqali ishlayotgan bo'lsa ham) ilova bo'sh ekranda qotib
//! qoladi. Shuning uchun server nusxani o'zi olib turadi: bitta ulanish kamayadi, ilova tezroq
//! ochiladi. Nusxa hali olinmagan bo'lsa odam Telegram manziliga yo'naltiriladi.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use sha2::{Digest, Sha256};

pub const SOURCE: &str = "https://telegram.org/js/telegram-web-app.js";
const REFRESH: Duration = Duration::from_secs(6 * 3_600);

#[derive(Default)]
pub struct WebAppJs {
    /// Skript va uning belgisi (ETag).
    copy: RwLock<Option<(Bytes, String)>>,
}

impl WebAppJs {
    /// Nusxani almashtirish. Xato sahifasi yoki chala fayl qabul qilinmaydi: oldingisi qoladi.
    pub fn put(&self, body: Bytes) -> bool {
        let real = (20_000..1_000_000).contains(&body.len())
            && std::str::from_utf8(&body)
                .is_ok_and(|s| ["Telegram", "WebApp", "receiveEvent", "postEvent"].iter().all(|w| s.contains(w)));
        if real {
            let etag = format!("\"{}\"", hex::encode(&Sha256::digest(&body)[..8]));
            *self.copy.write().expect("qulf") = Some((body, etag));
        }
        real
    }

    pub fn respond(&self, headers: &HeaderMap) -> Response {
        let Some((body, etag)) = self.copy.read().expect("qulf").clone() else {
            return ([(header::CACHE_CONTROL, "no-store")], Redirect::temporary(SOURCE)).into_response();
        };
        // Oradagi server siqib yuborsa belgi oldiga `W/` qo'shiladi, shuning uchun ichidan qidiramiz.
        let same = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains(&etag));
        let head = [
            // telegram.org ham shunday beradi (4 kun): har ochilishda qayta so'ralmasin.
            (header::CACHE_CONTROL, "public, max-age=345600, stale-while-revalidate=2592000".to_string()),
            (header::ETAG, etag),
        ];
        if same {
            return (StatusCode::NOT_MODIFIED, head).into_response();
        }
        (head, [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], body).into_response()
    }

    /// Server ishlab turganda nusxa yangilanib turadi. Olinmasa oldingisi ishlayveradi.
    pub async fn keep_fresh(self: Arc<Self>, source: String) {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build().expect("HTTP mijoz");
        let mut wait = Duration::from_secs(5);
        loop {
            match self.fetch(&http, &source).await {
                Ok(()) => {
                    wait = Duration::from_secs(5);
                    tokio::time::sleep(REFRESH).await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Telegram skripti olinmadi, qayta urinaman");
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(Duration::from_secs(1_800));
                }
            }
        }
    }

    async fn fetch(&self, http: &reqwest::Client, source: &str) -> Result<(), String> {
        let res = http.get(source).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
        let body = res.bytes().await.map_err(|e| e.to_string())?;
        let size = body.len();
        self.put(body).then_some(()).ok_or_else(|| format!("skriptga o'xshamaydi ({size} bayt)"))
    }
}
