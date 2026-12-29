use std::sync::Arc;
use std::time::{Duration, Instant};

use kartaxona_server::bank::{Bank, MigrateError};
use kartaxona_server::{app, config::Config, handover};
use tokio::sync::oneshot;
use tracing_subscriber::EnvFilter;

/// Baza javob bermasa server shuncha kutadi, keyin balanslarsiz ochiladi (bot bilan o'ynash mumkin).
const DB_WAIT: Duration = Duration::from_secs(20);
/// Qulagan nusxaning tikishlari shuncha vaqtdan keyin qaytariladi: yangilanishda eski nusxa hali o'ynatib
/// turgan bo'lishi mumkin.
const REFUND_AFTER: Duration = Duration::from_secs(120);

/// Tanga daftari: `DATABASE_URL` bo'lsa PostgreSQL, bo'lmasa xotira. Daftar tayyor bo'lguncha kutadi.
///
/// Port shundan keyin ochiladi. Yangilanishda Render shu paytgacha o'yinchilarni eski nusxada ushlab turadi;
/// jadvallarini yangilay olmagan nusxa esa umuman ochilmaydi va eskisi ishlab turaveradi.
async fn open_bank() -> Bank {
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
    let (open, opened) = oneshot::channel();
    tokio::spawn(prepare(url, bank.clone(), open));
    let _ = opened.await;
    bank
}

async fn ready(url: &str, bank: &Bank) -> Result<(), MigrateError> {
    Bank::migrate(url).await?;
    // Shundan keyin eski nusxa stollarini shu nusxaga qoldirishi mumkin.
    bank.announce().await.map_err(|e| MigrateError::Offline(format!("{e:?}")))
}

/// Jadvallarni tayyorlash, keyin qulagan nusxalardan qolgan tikishlarni qaytarish.
async fn prepare(url: String, bank: Bank, open: oneshot::Sender<()>) {
    let mut open = Some(open);
    let start = Instant::now();
    let mut wait = Duration::from_secs(1);
    loop {
        match ready(url.trim(), &bank).await {
            Ok(()) => break,
            Err(e @ MigrateError::Offline(_)) => {
                tracing::warn!(error = %e, "qayta urinaman");
                if start.elapsed() > DB_WAIT {
                    if let Some(open) = open.take() {
                        tracing::warn!("baza javob bermayapti: server balanslarsiz ochiladi");
                        let _ = open.send(());
                    }
                }
            }
            Err(e @ MigrateError::Broken(_)) => tracing::error!(error = %e, "jadvallar yangilanmadi, qayta urinaman"),
        }
        tokio::time::sleep(wait).await;
        wait = (wait * 2).min(Duration::from_secs(60));
    }
    tracing::info!("tanga daftari tayyor (PostgreSQL)");
    if let Some(open) = open {
        let _ = open.send(());
    }
    tokio::time::sleep(REFUND_AFTER).await;
    match bank.refund_others().await {
        Ok(list) if !list.is_empty() => tracing::info!(count = list.len(), "eski tikishlar qaytarildi"),
        Ok(_) => {}
        Err(e) => tracing::warn!(error = ?e, "eski tikishlarni qaytarib bo'lmadi"),
    }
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
    let bank = tokio::select! {
        bank = open_bank() => bank,
        _ = shutdown_signal() => return,
    };
    let state = app::state_with_bank(&config, bank.clone());
    let registry = Arc::clone(&state.registry);
    if bank.is_persistent() {
        tokio::spawn(handover::take_over(Arc::clone(&registry), bank.clone()));
    }
    tokio::spawn(Arc::clone(&registry).keep_rooms());
    tokio::spawn(Arc::clone(&registry).keep_announcing());
    tokio::spawn(kartaxona_server::league::season_worker(bank.clone()));
    state.tours.daily().await;
    tokio::spawn(kartaxona_server::battle::worker(Arc::clone(&state.social.battles)));
    if config.static_dir.is_some() {
        tokio::spawn(state.web_app_js.clone().keep_fresh(kartaxona_server::webjs::SOURCE.into()));
    }
    if let Some(tg) = state.telegram.clone() {
        tokio::spawn(tg.setup_with_retry());
    }
    tokio::spawn(kartaxona_server::gate::watch(Arc::clone(&state)));
    tokio::spawn(kartaxona_server::gate::count(Arc::clone(&state)));
    let social = Arc::clone(&state.social);
    let friends = Arc::clone(&state.social);
    tokio::spawn(kartaxona_server::promo::worker(Arc::clone(&state.social), bank.clone()));
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30 * 60)).await;
        loop {
            friends.inviter.remind().await;
            tokio::time::sleep(Duration::from_secs(3_600)).await;
        }
    });
    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind(config.addr).await.unwrap_or_else(|e| {
        eprintln!("{} manzilini ochib bo'lmadi: {e}", config.addr);
        std::process::exit(1);
    });
    tracing::info!(addr = %config.addr, "server ishga tushdi");
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            tracing::info!("server o'chmoqda");
            handover::hand_over(&registry, &bank).await;
        })
        .await
        .expect("server");
    // Eskirgan e'lon guruhda osilib qolmasin.
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), social.crier.clean_up()).await;
}
