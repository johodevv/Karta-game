use std::time::Duration;

use kartaxona_server::bank::Bank;
use kartaxona_server::{app, config::Config};
use tracing_subscriber::EnvFilter;

/// Tanga daftari: `DATABASE_URL` bo'lsa PostgreSQL, bo'lmasa xotira.
fn open_bank() -> Bank {
    let Some(url) = std::env::var("DATABASE_URL").ok().filter(|v| !v.trim().is_empty()) else {
        tracing::warn!("DATABASE_URL yo'q: tangalar xotirada, server qayta ishga tushsa yo'qoladi");
        return Bank::memory();
    };
    let bank = match Bank::postgres(url.trim()) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let worker = bank.clone();
    tokio::spawn(async move {
        let mut wait = Duration::from_secs(2);
        loop {
            match Bank::migrate(url.trim()).await {
                Ok(()) => {
                    tracing::info!("tanga daftari tayyor (PostgreSQL)");
                    break;
                }
                Err(e) => {
                    tracing::warn!(error = %e, "migratsiya bajarilmadi, qayta urinaman");
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(Duration::from_secs(60));
                }
            }
        }
        // Oldingi nusxa o'chishga ulgurmagan bo'lsa uning stollari bilan
        // to'qnashmaslik uchun biroz kutamiz, keyin qolgan tikishlarni qaytaramiz.
        tokio::time::sleep(Duration::from_secs(120)).await;
        match worker.refund_others().await {
            Ok(list) if !list.is_empty() => tracing::info!(count = list.len(), "eski tikishlar qaytarildi"),
            Ok(_) => {}
            Err(e) => tracing::warn!(error = ?e, "eski tikishlarni qaytarib bo'lmadi"),
        }
    });
    bank
}

/// Render to'xtatishdan oldin SIGTERM yuboradi.
async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut term = signal(SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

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
    let bank = open_bank();
    let state = app::state_with_bank(&config, bank.clone());
    tokio::spawn(kartaxona_server::league::season_worker(bank.clone()));
    if config.static_dir.is_some() {
        tokio::spawn(state.web_app_js.clone().keep_fresh(kartaxona_server::webjs::SOURCE.into()));
    }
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
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            tracing::info!("server o'chmoqda: muzlatilgan tikishlar qaytariladi");
            bank.close();
            match bank.refund_own().await {
                Ok(list) => tracing::info!(count = list.len(), "tikishlar qaytarildi"),
                Err(e) => tracing::error!(error = ?e, "tikishlarni qaytarib bo'lmadi"),
            }
        })
        .await
        .expect("server");
}
