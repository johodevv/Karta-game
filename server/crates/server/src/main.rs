use kartaxona_server::{app, config::Config};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,tower_http=warn")))
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sozlama xatosi: {e}");
            std::process::exit(2);
        }
    };
    if config.auth.bot_token.is_none() && !config.auth.dev_login {
        tracing::warn!("BOT_TOKEN ham, DEV_LOGIN=1 ham yo'q: hech kim kira olmaydi");
    }
    if config.auth.dev_login {
        tracing::warn!("DEV_LOGIN=1 yoqilgan: faqat mahalliy sinov uchun, ishchi serverda o'chiring");
    }
    if config.telegram.is_none() && config.auth.bot_token.is_some() {
        tracing::warn!("BOT_TOKEN bor, lekin PUBLIC_URL yo'q: Telegram bot sozlanmaydi");
    }
    let state = app::state(&config);
    if let Some(tg) = state.telegram.clone() {
        tokio::spawn(tg.setup_with_retry());
    }
    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind(config.addr).await.unwrap_or_else(|e| {
        eprintln!("{} manzilini ochib bo'lmadi: {e}", config.addr);
        std::process::exit(1);
    });
    tracing::info!(addr = %config.addr, "server ishga tushdi");
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server");
}
