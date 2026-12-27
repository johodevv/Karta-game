//! Statik fayllar kesh siyosati: versiyali fayl uzoq keshlanadi, sahifa har safar tekshiriladi.

use kartaxona_server::app;
use kartaxona_server::auth::AuthConfig;
use kartaxona_server::config::Config;
use kartaxona_server::table::Timing;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

async fn get(addr: std::net::SocketAddr, path: &str) -> String {
    get_with(addr, path, "").await
}

async fn get_with(addr: std::net::SocketAddr, path: &str, header: &str) -> String {
    let mut s = TcpStream::connect(addr).await.unwrap();
    let ask = format!("GET {path} HTTP/1.1\r\nHost: x\r\n{header}Connection: close\r\n\r\n");
    s.write_all(ask.as_bytes()).await.unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).await.unwrap();
    let text = String::from_utf8_lossy(&out).to_string();
    text.split("\r\n\r\n").next().unwrap().to_lowercase()
}

fn cache(head: &str) -> &str {
    head.lines().find_map(|l| l.strip_prefix("cache-control: ")).unwrap_or("")
}

#[tokio::test]
async fn versioned_files_are_cached_long_pages_are_revalidated() {
    let dir = std::env::temp_dir().join(format!("kx-static-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("assets/cards")).unwrap();
    std::fs::write(dir.join("index.html"), "<!doctype html>").unwrap();
    std::fs::write(dir.join("app.js"), "1").unwrap();
    std::fs::write(dir.join("assets/bg.webp"), "x").unwrap();
    std::fs::write(dir.join("assets/cards/AS.webp"), "x").unwrap();
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: Some(dir.clone()),
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: None,
    };
    let router = app::router(app::state(&config), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    assert_eq!(cache(&get(addr, "/").await), "no-cache", "sahifa har safar tekshiriladi");
    assert_eq!(cache(&get(addr, "/index.html?v=25").await), "no-cache");
    assert_eq!(cache(&get(addr, "/app.js?v=25").await), "public, max-age=31536000, immutable");
    assert_eq!(cache(&get(addr, "/assets/cards/AS.webp?v=25").await), "public, max-age=31536000, immutable");
    assert_eq!(cache(&get(addr, "/app.js").await), "no-cache", "versiyasiz skript tekshiriladi");
    assert!(cache(&get(addr, "/assets/bg.webp").await).starts_with("public, max-age=86400"));
    assert_eq!(cache(&get(addr, "/health").await), "no-cache");
    let missing = get(addr, "/assets/yoq.webp?v=1").await;
    assert!(missing.starts_with("http/1.1 404"));
    assert_eq!(cache(&missing), "no-cache", "topilmagan fayl keshlanmaydi");
    let _ = std::fs::remove_dir_all(dir);
}

/// Telegram skripti: nusxa bo'lmasa Telegram manziliga yo'naltiriladi, bo'lsa o'zimizdan beriladi.
#[tokio::test]
async fn telegram_script_is_served_from_our_own_copy() {
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: None,
    };
    let state = app::state(&config);
    let router = app::router(state.clone(), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let path = "/telegram-web-app.js";

    let first = get(addr, path).await;
    assert!(first.starts_with("http/1.1 307") && first.contains("location: https://telegram.org/js/"), "{first}");
    assert_eq!(cache(&first), "no-store", "yo'naltirish keshda qolmaydi");

    // Xato sahifasi va chala fayl qabul qilinmaydi.
    assert!(!state.web_app_js.put("<html>502 Bad Gateway</html>".into()));
    assert!(!state.web_app_js.put("x".repeat(50_000).into()));
    assert!(get(addr, path).await.starts_with("http/1.1 307"));

    // Manba o'rnida kichik server: nusxani server o'zi olib keladi.
    let script = format!("/* Telegram WebApp receiveEvent postEvent */{}", " ".repeat(30_000));
    let source = axum::Router::new().route("/tg.js", axum::routing::get(move || async move { script }));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let from = format!("http://{}/tg.js", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, source).await.unwrap() });
    tokio::spawn(state.web_app_js.clone().keep_fresh(from));
    let mut own = String::new();
    for _ in 0..100 {
        own = get(addr, path).await;
        if own.starts_with("http/1.1 200") {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    }
    assert!(own.starts_with("http/1.1 200") && own.contains("content-type: text/javascript"), "{own}");
    assert!(cache(&own).starts_with("public, max-age=345600"), "{own}");

    // O'zgarmagan bo'lsa qayta yuklanmaydi (siqilgan javobdagi `W/` belgi bilan ham).
    let etag = own.lines().find_map(|l| l.strip_prefix("etag: ")).unwrap();
    let again = get_with(addr, path, &format!("If-None-Match: W/{etag}\r\n")).await;
    assert!(again.starts_with("http/1.1 304"), "{again}");
    assert!(get_with(addr, path, "If-None-Match: \"boshqa\"\r\n").await.starts_with("http/1.1 200"));
}
