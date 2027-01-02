use mafia_core::catalog::Catalog;
use mafia_server::{
    api::{self, AppState},
    store,
    telegram::{self, Telegram},
};
use sqlx::postgres::PgPoolOptions;
use std::{env, sync::Arc, time::Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("info,sqlx=warn,reqwest=warn")
        .init();
    let catalog = Arc::new(Catalog::load()?);
    let owners = mafia_server::admin::owner_ids(&env::var("MAFIA_OWNER_IDS").unwrap_or_default())?;
    let payments_enabled = env::var("MAFIA_PAYMENTS_ENABLED").as_deref() == Ok("true");
    if let Ok(url) = env::var("MAFIA_MINI_APP_URL")
        && !url.is_empty()
        && telegram::mini_app_url(&url).is_none()
    {
        return Err("MAFIA_MINI_APP_URL must be HTTPS without embedded credentials".into());
    }
    if payments_enabled && env::var("MAFIA_BOT_ENABLED").as_deref() != Ok("true") {
        return Err("Stars payments require the dedicated Mafia Telegram worker".into());
    }
    if payments_enabled {
        let support = env::var("MAFIA_SUPPORT_USERNAME").unwrap_or_default();
        if !(5..=32).contains(&support.len())
            || !support
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err("Stars payments require MAFIA_SUPPORT_USERNAME for /paysupport".into());
        }
    }
    // Validate identity before opening a database, migrating, or spawning a worker.
    let token = env::var("MAFIA_BOT_TOKEN").ok().filter(|t| !t.is_empty());
    if let Some(ref token) = token {
        let id = token
            .split(':')
            .next()
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or("Invalid Mafia bot token format")?;
        let expected = env::var("MAFIA_EXPECTED_BOT_ID")?.parse::<i64>()?;
        if id != expected || [8823453910, 9242607694].contains(&id) {
            return Err("Mafia bot identity guard failed".into());
        }
    }
    let pool = if let Ok(url) = env::var("MAFIA_DATABASE_URL") {
        if !url.starts_with("postgresql://") && !url.starts_with("postgres://") {
            return Err("MAFIA_DATABASE_URL must be PostgreSQL".into());
        }
        let pool = PgPoolOptions::new()
            .max_connections(3)
            .acquire_timeout(Duration::from_secs(5))
            .connect(&url)
            .await
            .map_err(|_| "Mafia database connection failed; credentials redacted")?;
        if env::var("MAFIA_RUN_MIGRATIONS").as_deref() == Ok("true") {
            store::migrate(&pool)
                .await
                .map_err(|_| "Mafia schema migration failed; details redacted")?;
        }
        Some(pool)
    } else {
        None
    };
    let mut worker = if env::var("MAFIA_BOT_ENABLED").as_deref() == Ok("true") {
        let pool = pool
            .clone()
            .ok_or("Mafia bot requires its own database configuration")?;
        let expected = env::var("MAFIA_EXPECTED_BOT_ID")?.parse::<i64>()?;
        let token = env::var("MAFIA_BOT_TOKEN").map_err(|_| "MAFIA_BOT_TOKEN required")?;
        let bot = Telegram::new(token)?;
        let c = catalog.clone();
        Some(tokio::spawn(async move {
            telegram::run(bot, expected, pool, c).await
        }))
    } else {
        None
    };
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8090".into())
        .parse::<u16>()?;
    let address = env::var("BIND_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1".into())
        .parse::<std::net::IpAddr>()?;
    let listener = tokio::net::TcpListener::bind((address, port)).await?;
    tracing::info!(
        port,
        roles = catalog.roles.len(),
        "Mafia Rust development service started; reference parity not yet verified"
    );
    let mut state = AppState::new(catalog, pool);
    state.owners = Arc::new(owners);
    state.rooms_enabled = env::var("MAFIA_ROOMS_ENABLED").as_deref() == Ok("true");
    let room_timer = if env::var("MAFIA_ROOMS_ENABLED").as_deref() == Ok("true") {
        let pool = state
            .pool
            .clone()
            .ok_or("Mafia rooms require their own database")?;
        Some(tokio::spawn(async move {
            let mut clock = tokio::time::interval(Duration::from_secs(1));
            clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut social_tick = 0_u32;
            loop {
                clock.tick().await;
                for _ in 0..20 {
                    match mafia_server::robots::tick_one(&pool).await {
                        Ok(true) => {}
                        Ok(false) => break,
                        Err(_) => {
                            tracing::warn!(
                                "Mafia virtual participant tick failed; transaction rolled back"
                            );
                            break;
                        }
                    }
                }
                social_tick += 1;
                if social_tick >= 60 {
                    social_tick = 0;
                    if mafia_server::league::tick(&pool).await.is_err() {
                        tracing::warn!("Mafia weekly settlement failed; transaction rolled back");
                    }
                }
                for _ in 0..20 {
                    match mafia_server::rooms::tick_one(&pool).await {
                        Ok(true) => {}
                        Ok(false) => break,
                        Err(_) => {
                            tracing::warn!("Mafia room tick failed; transaction rolled back");
                            break;
                        }
                    }
                }
            }
        }))
    } else {
        None
    };
    state.brand_name = env::var("MAFIA_BRAND_NAME")
        .unwrap_or_else(|_| "Mafia".into())
        .into();
    state.bot_username = env::var("MAFIA_BOT_USERNAME").unwrap_or_default().into();
    state.auth = Arc::new(mafia_server::auth::AuthConfig { bot_token: token });
    if env::var("MAFIA_BOT_ENABLED").as_deref() == Ok("true") {
        state.telegram_bot = Some(Arc::new(Telegram::new(
            state.auth.bot_token.clone().ok_or("Mafia token required")?,
        )?));
    }
    if payments_enabled {
        let token = state
            .auth
            .bot_token
            .clone()
            .ok_or("Stars payments require a Mafia token")?;
        state.payment_bot = Some(Arc::new(Telegram::new(token)?));
    }
    let server = axum::serve(listener, api::router(state)).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    });
    if let Some(ref mut task) = worker {
        tokio::select! {
            result=server => result?,
            result=task => { result??; return Err("Mafia bot stopped".into()); }
        }
    } else {
        server.await?;
    }
    if let Some(task) = worker {
        task.abort();
    }
    if let Some(task) = room_timer {
        task.abort();
    }
    Ok(())
}
