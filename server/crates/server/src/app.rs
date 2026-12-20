//! HTTP marshrutlari.

use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::auth::AuthConfig;
use crate::config::Config;
use crate::registry::Registry;
use crate::ws;

pub struct AppState {
    pub auth: AuthConfig,
    pub registry: Arc<Registry>,
}

pub fn state(config: &Config) -> Arc<AppState> {
    Arc::new(AppState { auth: config.auth.clone(), registry: Registry::new(config.timing, config.max_tables) })
}

/// UptimeRobot va Render tekshiruvi uchun. Maxfiy narsa qaytarmaydi.
async fn health(State(app): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION"), "tables": app.registry.len() }))
}

pub fn router(app: Arc<AppState>, config: &Config) -> Router {
    let mut router = Router::new().route("/health", get(health)).route("/ws", get(ws::handler));
    match &config.static_dir {
        Some(dir) => router = router.fallback_service(ServeDir::new(dir)),
        None => router = router.route("/", get(|| async { "KartaXona server ishlayapti. Holat: /health" })),
    }
    router.with_state(app).layer(TraceLayer::new_for_http())
}
