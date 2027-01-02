use crate::{
    admin,
    auth::{self, AuthConfig, AuthError},
    couples,
    economy::{self, EconomyError, Mutation},
    groups, league, payments,
    profiles::{self, ProfilePatch},
    rooms,
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use mafia_core::catalog::{Catalog, MAIN_MENU};
use mafia_core::shop::{PRODUCTS, STAR_PACKAGES};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};
use tokio::sync::Mutex;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

#[derive(Clone)]
pub struct AppState {
    pub catalog: Arc<Catalog>,
    pub pool: Option<PgPool>,
    pub auth: Arc<AuthConfig>,
    pub brand_name: Arc<str>,
    pub bot_username: Arc<str>,
    pub limiter: Arc<Mutex<HashMap<String, (i64, u32)>>>,
    pub owners: Arc<BTreeSet<i64>>,
    pub payment_bot: Option<Arc<crate::telegram::Telegram>>,
    pub rooms_enabled: bool,
    pub telegram_bot: Option<Arc<crate::telegram::Telegram>>,
    pub voice: Arc<crate::voice::Hub>,
}

impl AppState {
    pub fn new(catalog: Arc<Catalog>, pool: Option<PgPool>) -> Self {
        Self {
            catalog,
            pool,
            auth: Arc::new(AuthConfig::default()),
            brand_name: "Mafia".into(),
            bot_username: "".into(),
            limiter: Arc::default(),
            owners: Arc::default(),
            payment_bot: None,
            rooms_enabled: false,
            telegram_bot: None,
            voice: Arc::default(),
        }
    }
    fn db(&self) -> Result<&PgPool, ApiError> {
        self.pool.as_ref().ok_or(ApiError::Unavailable)
    }
    fn rooms_db(&self) -> Result<&PgPool, ApiError> {
        if !self.rooms_enabled {
            return Err(ApiError::Room(rooms::Error::Unavailable));
        }
        self.db()
    }
    async fn limit(&self, key: String, max: u32) -> Result<(), ApiError> {
        let now = auth::unix_now();
        let mut map = self.limiter.lock().await;
        if map.len() > 5000 {
            map.retain(|_, (start, _)| now.saturating_sub(*start) < 60);
        }
        if map.len() > 10000 {
            return Err(ApiError::RateLimited);
        }
        let entry = map.entry(key).or_insert((now, 0));
        if now.saturating_sub(entry.0) >= 60 {
            *entry = (now, 0)
        }
        if entry.1 >= max {
            return Err(ApiError::RateLimited);
        }
        entry.1 += 1;
        Ok(())
    }
    pub async fn authorize(&self, headers: &HeaderMap) -> Result<i64, ApiError> {
        let token = bearer(headers)?;
        let owner = auth::actor(self.db()?, token).await?;
        self.limit(format!("user:{owner}"), 240).await?;
        if !self.owners.contains(&owner) {
            let missing =
                crate::subscriptions::missing(self.db()?, self.telegram_bot.as_deref(), owner)
                    .await?;
            if !missing.is_empty() {
                return Err(ApiError::Subscription(missing));
            }
        }
        Ok(owner)
    }
}

#[derive(Debug)]
pub enum ApiError {
    Subscription(Vec<Value>),
    Auth(AuthError),
    Economy(EconomyError),
    Unavailable,
    RateLimited,
    Room(rooms::Error),
    Admin(admin::Error),
    Payment(payments::Error),
}
impl From<payments::Error> for ApiError {
    fn from(e: payments::Error) -> Self {
        Self::Payment(e)
    }
}
impl From<admin::Error> for ApiError {
    fn from(e: admin::Error) -> Self {
        Self::Admin(e)
    }
}
impl From<rooms::Error> for ApiError {
    fn from(e: rooms::Error) -> Self {
        Self::Room(e)
    }
}
impl From<AuthError> for ApiError {
    fn from(e: AuthError) -> Self {
        Self::Auth(e)
    }
}
impl From<EconomyError> for ApiError {
    fn from(e: EconomyError) -> Self {
        Self::Economy(e)
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if let Self::Subscription(channels) = &self {
            return (StatusCode::FORBIDDEN,Json(json!({"error":{"code":"subscription_required","message":"Davom etish uchun kanallarga obuna bo‘ling.","channels":channels}}))).into_response();
        }
        let (status, code, message) = match &self {
            Self::Subscription(_) => (
                StatusCode::FORBIDDEN,
                "subscription_required",
                "Obuna talab qilinadi.".into(),
            ),
            Self::Auth(AuthError::Disabled) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "auth_not_configured",
                "Telegram orqali kirish hali sozlanmagan.".into(),
            ),
            Self::Auth(AuthError::Database)
            | Self::Economy(EconomyError::Database)
            | Self::Unavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "temporarily_unavailable",
                "Xizmat vaqtincha mavjud emas. Qayta urinib ko‘ring.".into(),
            ),
            Self::Auth(e) => (StatusCode::UNAUTHORIZED, "unauthorized", e.to_string()),
            Self::Economy(EconomyError::Conflict) | Self::Economy(EconomyError::Claimed) => (
                StatusCode::CONFLICT,
                "conflict",
                match &self {
                    Self::Economy(e) => e.to_string(),
                    _ => String::new(),
                },
            ),
            Self::Economy(e) => (StatusCode::BAD_REQUEST, "invalid_operation", e.to_string()),
            Self::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "Biroz kutib qayta urinib ko‘ring.".into(),
            ),
            Self::Room(
                rooms::Error::Database
                | rooms::Error::Unavailable
                | rooms::Error::Economy(EconomyError::Database),
            ) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "room_unavailable",
                "Xona vaqtincha mavjud emas.".into(),
            ),
            Self::Room(rooms::Error::NotFound) => (
                StatusCode::NOT_FOUND,
                "room_not_found",
                "Xona topilmadi yoki unga kirish huquqingiz yo‘q.".into(),
            ),
            Self::Room(rooms::Error::Game(
                mafia_core::city::Error::Stale | mafia_core::city::Error::Expired,
            )) => (
                StatusCode::CONFLICT,
                "room_changed",
                "O‘yin bosqichi o‘zgargan. Oynani yangilang.".into(),
            ),
            Self::Room(rooms::Error::Bunker(mafia_core::bunker::Error::Phase)) => (
                StatusCode::CONFLICT,
                "room_changed",
                "O‘yin bosqichi o‘zgargan. Oynani yangilang.".into(),
            ),
            Self::Room(e) => (StatusCode::BAD_REQUEST, "room_operation", e.to_string()),
            Self::Admin(admin::Error::Forbidden) => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "Bu amal uchun boshqaruv ruxsatingiz yo‘q.".into(),
            ),
            Self::Admin(
                admin::Error::Database
                | admin::Error::Economy(EconomyError::Database)
                | admin::Error::Room(rooms::Error::Database),
            ) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "admin_unavailable",
                "Boshqaruv xizmati vaqtincha mavjud emas.".into(),
            ),
            Self::Admin(e) => (StatusCode::BAD_REQUEST, "admin_operation", e.to_string()),
            Self::Payment(payments::Error::Invalid) => (
                StatusCode::BAD_REQUEST,
                "invalid_payment",
                "To‘lov yoki buyurtma ma’lumotlari yaroqsiz.".into(),
            ),
            Self::Payment(_) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "payment_unavailable",
                "To‘lov hozir mavjud emas.".into(),
            ),
        };
        (
            status,
            Json(json!({"error":{"code":code,"message":message}})),
        )
            .into_response()
    }
}

fn bearer(headers: &HeaderMap) -> Result<&str, ApiError> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .filter(|s| s.len() == 64)
        .ok_or(ApiError::Auth(AuthError::Invalid))
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route(
            "/health/live",
            get(|| async { Json(json!({"ok":true,"service":"mafia-server"})) }),
        )
        .route("/health/ready", get(ready))
        .route("/api/v1/catalog/roles", get(roles))
        .route("/api/v1/catalog/roles/{code}", get(role))
        .route("/api/v1/catalog/menu", get(menu))
        .route("/api/v1/catalog/shop", get(shop_catalog))
        .route("/api/v1/config", get(config))
        .route("/api/v1/auth/telegram", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/me", get(me).patch(patch_me))
        .route("/api/v1/me/transactions", get(history))
        .route("/api/v1/economy", post(mutate))
        .route("/api/v1/recipients", get(recipient))
        .route("/api/v1/ranking", get(ranking))
        .route("/api/v1/rooms", get(room_list).post(room_create))
        .route("/api/v1/rooms/join", post(room_join))
        .route("/api/v1/rooms/{code}", get(room_get))
        .route("/api/v1/rooms/{code}/start", post(room_start))
        .route("/api/v1/rooms/{code}/action", post(room_action))
        .route("/api/v1/rooms/{code}/leave", post(room_leave))
        .route("/api/v1/rooms/{code}/trade", post(room_trade))
        .route("/api/v1/rooms/{code}/voice", get(crate::voice::upgrade))
        .route("/api/v1/rooms/{code}/bots", post(room_bots))
        .route(
            "/api/v1/rooms/{code}/chat",
            get(room_chat).post(room_chat_post),
        )
        .route("/api/v1/admin", post(admin_mutate))
        .route("/api/v1/admin/{section}", get(admin_read))
        .route("/api/v1/payments/invoice", post(payment_invoice))
        .route("/api/v1/payments/{id}", get(payment_status))
        .route("/api/v1/league", get(league_view))
        .route("/api/v1/league/claim", post(league_claim))
        .route("/api/v1/league/decoration", post(decoration_select))
        .route("/api/v1/families", post(family_create))
        .route("/api/v1/families/leave", post(family_leave))
        .route("/api/v1/families/{id}/join", post(family_join))
        .route("/api/v1/couples", get(couples_view))
        .route("/api/v1/groups", get(group_list))
        .route("/api/v1/groups/{id}", get(group_get).patch(group_patch))
        .route("/api/v1/groups/{id}/premium", post(group_premium))
        .route("/api/v1/couples/find", post(couples_find))
        .route("/api/v1/couples/request", post(couples_request))
        .route("/api/v1/couples/accept", post(couples_accept))
        .route("/api/v1/couples/decline", post(couples_decline))
        .route("/api/v1/couples/leave", post(couples_leave))
        .fallback_service(
            ServeDir::new(std::env::var("MAFIA_STATIC_DIR").unwrap_or_else(|_| "web".into()))
                .append_index_html_on_directories(true),
        )
        .layer(DefaultBodyLimit::max(32768))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            header::HeaderValue::from_static("nosniff"),
        ))
        .with_state(state)
}

async fn ready(State(s): State<AppState>) -> (StatusCode, Json<Value>) {
    let ready = if let Some(pool) = s.pool {
        sqlx::query_scalar::<_, i32>("SELECT max(version) FROM mafia.schema_versions")
            .fetch_optional(&pool)
            .await
            .ok()
            .flatten()
            .is_some_and(|v| v >= 17)
    } else {
        false
    };
    (
        if ready {
            StatusCode::OK
        } else {
            StatusCode::SERVICE_UNAVAILABLE
        },
        Json(json!({"ok":ready})),
    )
}

async fn roles(State(s): State<AppState>) -> Json<Value> {
    Json(json!({"reference":s.catalog.as_ref(),"gameplay_ready":false}))
}

async fn role(State(s): State<AppState>, Path(code): Path<String>) -> (StatusCode, Json<Value>) {
    match s.catalog.role(&code) {
        Some(role) => (
            StatusCode::OK,
            Json(json!({"role":role,"gameplay_ready":false})),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"error":"role_not_found"})),
        ),
    }
}

async fn menu() -> Json<Value> {
    Json(
        json!({"rows":MAIN_MENU.iter().map(|row| row.iter().map(|&(label, code)| json!({"label":label,"code":code})).collect::<Vec<_>>()).collect::<Vec<_>>() }),
    )
}

async fn shop_catalog(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    let mut products = json!(PRODUCTS);
    if let Some(pool) = s.pool {
        use sqlx::Row;
        for r in sqlx::query("SELECT code,price,enabled FROM mafia.shop_overrides")
            .fetch_all(&pool)
            .await
            .map_err(|_| ApiError::Unavailable)?
        {
            let code: String = r.try_get("code").map_err(|_| ApiError::Unavailable)?;
            if let Some(p) = products
                .as_array_mut()
                .and_then(|a| a.iter_mut().find(|p| p["code"] == code))
            {
                p["price"] = json!(
                    r.try_get::<i64, _>("price")
                        .map_err(|_| ApiError::Unavailable)?
                );
                p["enabled"] = json!(
                    r.try_get::<bool, _>("enabled")
                        .map_err(|_| ApiError::Unavailable)?
                );
            }
        }
    }
    Ok(Json(
        json!({"products":products,"star_packages":STAR_PACKAGES,"exchange":{"diamond_to_sc":600,"sc_to_diamond":700},"vip_gifts":[{"period":"week","days":7,"diamonds":7},{"period":"month","days":30,"diamonds":30},{"period":"permanent","days":0,"diamonds":300}]}),
    ))
}
async fn config(State(s): State<AppState>) -> Json<Value> {
    let features = match &s.pool {
        Some(pool) => crate::features::list(pool)
            .await
            .unwrap_or_else(|_| json!([])),
        None => json!([]),
    };
    let bunker = if let Some(pool) = &s.pool {
        match pool.begin().await {
            Ok(mut tx) => match crate::bunker_catalog::read(&mut tx).await {
                Ok(config) => {
                    json!({"enabled":config.enabled,"max_capacity":config.catalog.as_ref().map_or(0,|c|c.professions.len().min(17)),"revision":config.catalog.as_ref().map(|c|&c.revision)})
                }
                Err(_) => json!({"enabled":false,"max_capacity":0}),
            },
            Err(_) => json!({"enabled":false,"max_capacity":0}),
        }
    } else {
        json!({"enabled":false,"max_capacity":0})
    };
    Json(
        json!({"brand_name":s.brand_name.as_ref(),"bot_username":s.bot_username.as_ref(),"auth_configured":s.auth.bot_token.is_some(),"gameplay_ready":false,"timezone":"Asia/Tashkent","reference_parity_verified":false,"features":features,"bunker":bunker}),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoginBody {
    init_data: String,
}
async fn login(
    State(s): State<AppState>,
    Json(body): Json<LoginBody>,
) -> Result<Json<Value>, ApiError> {
    let (identity, referrer) = auth::verify_init_data(
        &body.init_data,
        s.auth.bot_token.as_deref(),
        auth::unix_now(),
    )?;
    s.limit(format!("login:{}", identity.id), 10).await?;
    let referrer = if crate::features::enabled(s.db()?, "referrals")
        .await
        .map_err(|_| ApiError::Unavailable)?
    {
        referrer
    } else {
        None
    };
    let token = auth::login(s.db()?, &identity, referrer).await?;
    Ok(Json(
        json!({"access_token":token,"token_type":"Bearer","expires_in":3600}),
    ))
}
async fn logout(State(s): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let _owner = s.authorize(&headers).await?;
    let token = bearer(&headers)?;
    sqlx::query("DELETE FROM mafia.sessions WHERE token_hash=$1")
        .bind(auth::token_hash(token))
        .execute(s.db()?)
        .await
        .map_err(|_| ApiError::Unavailable)?;
    Ok(StatusCode::NO_CONTENT)
}
async fn me(State(s): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&headers).await?;
    let mut profile = profiles::profile(s.db()?, owner).await?;
    profile["admin"] = json!(admin::access(s.db()?, &s.owners, owner).await?);
    Ok(Json(profile))
}
async fn group_list(State(s): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(groups::list(s.db()?, &s.owners, owner).await?))
}
async fn group_premium(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let actor = s.authorize(&h).await?;
    let key = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Admin(admin::Error::Invalid))?;
    Ok(Json(
        groups::buy_premium(
            groups::Context {
                pool: s.db()?,
                owners: &s.owners,
                actor,
                bot: s.telegram_bot.as_deref(),
            },
            id,
            key,
        )
        .await?,
    ))
}
async fn group_get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(
        groups::get(s.db()?, &s.owners, owner, id, s.telegram_bot.as_deref()).await?,
    ))
}
async fn group_patch(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(settings): Json<groups::Settings>,
) -> Result<StatusCode, ApiError> {
    let actor = s.authorize(&h).await?;
    let key = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Admin(admin::Error::Invalid))?;
    groups::patch(
        groups::Context {
            pool: s.db()?,
            owners: &s.owners,
            actor,
            bot: s.telegram_bot.as_deref(),
        },
        id,
        settings,
        key,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn patch_me(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ProfilePatch>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&headers).await?;
    profiles::patch(s.db()?, owner, body).await?;
    Ok(Json(profiles::profile(s.db()?, owner).await?))
}
async fn history(State(s): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&headers).await?;
    Ok(Json(profiles::transactions(s.db()?, owner).await?))
}
async fn mutate(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Mutation>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&headers).await?;
    let key = headers
        .get("Idempotency-Key")
        .and_then(|h| h.to_str().ok())
        .ok_or(ApiError::Economy(EconomyError::Invalid))?;
    Ok(Json(
        economy::mutate(s.db()?, &s.catalog, owner, key, body).await?,
    ))
}
#[derive(Deserialize)]
struct RecipientQuery {
    q: String,
}
async fn recipient(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<RecipientQuery>,
) -> Result<Json<Value>, ApiError> {
    s.authorize(&headers).await?;
    Ok(Json(profiles::recipient(s.db()?, &q.q).await?))
}
#[derive(Deserialize)]
struct RankQuery {
    #[serde(default = "default_mode")]
    mode: String,
    #[serde(default = "default_metric")]
    metric: String,
}
fn default_mode() -> String {
    "mafia".into()
}
fn default_metric() -> String {
    "wins".into()
}
async fn ranking(
    State(s): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<RankQuery>,
) -> Result<Json<Value>, ApiError> {
    s.authorize(&headers).await?;
    Ok(Json(profiles::ranking(s.db()?, &q.mode, &q.metric).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdminQuery {
    #[serde(default)]
    q: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InvoiceBody {
    product_code: String,
}
async fn payment_invoice(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<InvoiceBody>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    s.limit(format!("invoice:{owner}"), 5).await?;
    let bot = s
        .payment_bot
        .as_deref()
        .ok_or(payments::Error::Unavailable)?;
    Ok(Json(
        payments::invoice(s.db()?, bot, owner, &b.product_code).await?,
    ))
}
async fn payment_status(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(payments::status(s.db()?, owner, &id).await?))
}
async fn admin_read(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(section): Path<String>,
    Query(q): Query<AdminQuery>,
) -> Result<Json<Value>, ApiError> {
    let actor = s.authorize(&h).await?;
    Ok(Json(
        admin::read(s.db()?, &s.owners, actor, &section, &q.q).await?,
    ))
}
async fn admin_mutate(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(req): Json<admin::Request>,
) -> Result<Json<Value>, ApiError> {
    let actor = s.authorize(&h).await?;
    let key = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Admin(admin::Error::Invalid))?;
    Ok(Json(
        admin::mutate(s.db()?, &s.owners, actor, key, req).await?,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomQuery {
    #[serde(default = "default_mode")]
    mode: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JoinBody {
    code: String,
}
async fn room_list(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(q): Query<RoomQuery>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(rooms::list(s.db()?, owner, &q.mode).await?))
}
async fn room_create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(body): Json<rooms::Create>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(rooms::create(s.rooms_db()?, owner, body).await?))
}
async fn room_join(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(body): Json<JoinBody>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    let group: Option<i64> =
        sqlx::query_scalar("SELECT group_chat_id FROM mafia.rooms WHERE code=$1")
            .bind(&body.code)
            .fetch_optional(s.db()?)
            .await
            .map_err(|_| ApiError::Unavailable)?
            .flatten();
    if let Some(chat) = group {
        let bot = s.telegram_bot.as_deref().ok_or(ApiError::Unavailable)?;
        let m = bot
            .call("getChatMember", json!({"chat_id":chat,"user_id":owner}))
            .await
            .map_err(|_| ApiError::Unavailable)?;
        if m["user"]["id"] != owner
            || !matches!(
                m["status"].as_str(),
                Some("creator" | "administrator" | "member")
            ) && !(m["status"] == "restricted" && m["is_member"] == true)
        {
            return Err(ApiError::Room(rooms::Error::NotFound));
        }
    }
    Ok(Json(rooms::join(s.rooms_db()?, owner, &body.code).await?))
}
async fn room_get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(rooms::get(s.db()?, owner, &code).await?))
}
async fn room_chat(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(crate::chat::view(s.db()?, owner, &code).await?))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatBody {
    body: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BotsBody {
    count: usize,
}
async fn room_bots(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<BotsBody>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    let key = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Economy(EconomyError::Invalid))?;
    Ok(Json(
        crate::robots::add(s.rooms_db()?, owner, &code, body.count, key).await?,
    ))
}
async fn room_chat_post(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<ChatBody>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    let key = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Economy(EconomyError::Invalid))?;
    Ok(Json(
        crate::chat::post(s.rooms_db()?, owner, &code, key, &body.body).await?,
    ))
}
async fn room_start(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(rooms::start(s.rooms_db()?, owner, &code).await?))
}
async fn room_action(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<rooms::Command>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    Ok(Json(
        rooms::action(s.rooms_db()?, owner, &code, body).await?,
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TradeBody {
    offer_id: i64,
    accept: bool,
}
async fn room_trade(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(b): Json<TradeBody>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&headers).await?;
    Ok(Json(
        rooms::trade(s.rooms_db()?, owner, &code, b.offer_id, b.accept).await?,
    ))
}
async fn room_leave(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let owner = s.authorize(&h).await?;
    rooms::leave(s.db()?, owner, &code).await?;
    Ok(Json(json!({"ok":true})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LeagueQuery {
    #[serde(default = "default_tab")]
    tab: String,
    #[serde(default)]
    q: String,
}
fn default_tab() -> String {
    "season".into()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CodeBody {
    code: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FamilyBody {
    name: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetBody {
    target: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CoupleRequestBody {
    request_id: i64,
}
async fn league_view(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(q): Query<LeagueQuery>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    Ok(Json(league::view(s.db()?, o, &q.tab, &q.q).await?))
}
async fn league_claim(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<CodeBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    league::claim(s.db()?, o, &b.code).await?;
    Ok(Json(json!({"ok":true})))
}
async fn decoration_select(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<CodeBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    league::select_decoration(s.db()?, o, &b.code).await?;
    Ok(Json(json!({"ok":true})))
}
async fn family_create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<FamilyBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    Ok(Json(
        json!({"id":league::family_create(s.db()?,o,&b.name).await?.to_string()}),
    ))
}
async fn family_join(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    league::family_join(s.db()?, o, id).await?;
    Ok(Json(json!({"ok":true})))
}
async fn family_leave(State(s): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    league::family_leave(s.db()?, o).await?;
    Ok(Json(json!({"ok":true})))
}
async fn couples_view(State(s): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    Ok(Json(couples::view(s.db()?, o).await?))
}
async fn couples_find(State(s): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    s.limit(format!("couple-find:{o}"), 10).await?;
    let k = h
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(EconomyError::Invalid)?;
    Ok(Json(couples::find(s.db()?, o, k).await?))
}
async fn couples_request(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<TargetBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    s.limit(format!("couple-request:{o}"), 10).await?;
    Ok(Json(couples::request(s.db()?, o, b.target).await?))
}
async fn couples_accept(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<CoupleRequestBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    couples::accept(s.db()?, o, b.request_id).await?;
    Ok(Json(json!({"ok":true})))
}
async fn couples_decline(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<CoupleRequestBody>,
) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    couples::decline(s.db()?, o, b.request_id).await?;
    Ok(Json(json!({"ok":true})))
}
async fn couples_leave(State(s): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    let o = s.authorize(&h).await?;
    couples::leave(s.db()?, o).await?;
    Ok(Json(json!({"ok":true})))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn app() -> Router {
        router(AppState::new(Arc::new(Catalog::load().unwrap()), None))
    }

    #[tokio::test]
    async fn readiness_never_claims_database_is_ready_without_a_database() {
        let live = app()
            .oneshot(Request::get("/health/live").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(live.status(), StatusCode::OK);
        let ready = app()
            .oneshot(Request::get("/health/ready").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(ready.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn catalog_includes_all_roles_but_does_not_claim_gameplay_parity() {
        let response = app()
            .oneshot(
                Request::get("/api/v1/catalog/roles")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["reference"]["roles"].as_array().unwrap().len(), 34);
        assert_eq!(value["gameplay_ready"], false);
        let missing = app()
            .oneshot(
                Request::get("/api/v1/catalog/roles/fake")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }
}
