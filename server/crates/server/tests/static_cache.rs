//! Statik fayllar kesh siyosati: versiyali fayl uzoq keshlanadi, sahifa har safar tekshiriladi.

use kartaxona_server::app;
use kartaxona_server::auth::AuthConfig;
use kartaxona_server::config::Config;
use kartaxona_server::table::Timing;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

async fn get(addr: std::net::SocketAddr, path: &str) -> String {
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes()).await.unwrap();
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
