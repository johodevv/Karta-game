//! Owner authority comes only from trusted server configuration, never a client field.
//! Delegated permissions are checked on every request and locked during mutations.
use crate::{
    auth::unix_now,
    economy::{self, EconomyError},
    rooms,
};
use mafia_core::{
    city::Role,
    shop::{self, Currency},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::collections::BTreeSet;

pub const PERMISSIONS: &[(&str, &str)] = &[
    ("chat.manage", "Xona matnli suhbati va moderatsiya"),
    ("features.manage", "Funksiyalarni alohida yoqish/o‘chirish"),
    ("voice.manage", "Ovozli suhbat va mikrofon cheklovlari"),
    ("subscriptions.manage", "Majburiy obuna kanallari"),
    ("broadcast.manage", "Xabar tarqatish kampaniyalari"),
    ("overview.read", "Umumiy ko‘rsatkichlar"),
    ("users.read", "Foydalanuvchilarni ko‘rish"),
    ("users.manage", "Hisobni cheklash va ochish"),
    ("economy.manage", "Balans, inventar va VIP boshqaruvi"),
    ("rooms.read", "O‘yin xonalarini ko‘rish"),
    ("rooms.manage", "O‘yinlarni bekor qilish"),
    ("settings.manage", "O‘yin sozlamalarini boshqarish"),
    ("shop.manage", "Do‘kon narxi va savdosini boshqarish"),
    ("payments.refund", "Stars qaytarishni so‘rash va kuzatish"),
    ("payments.read", "Stars buyurtmalarini ko‘rish"),
    ("audit.read", "Boshqaruv tarixini ko‘rish"),
    ("social.manage", "Liga va juftliklar sozlamalari"),
    ("league.read", "Mavsumlar va liga natijalari"),
    ("league.manage", "Mavsumni yakunlash va yangisini boshlash"),
    ("families.manage", "Oilalarni boshqarish"),
    ("couples.read", "Juftliklar ro‘yxati"),
    ("couples.manage", "Juftlikni tugatish"),
    ("bunker.manage", "Bunker katalogi va sozlamalari"),
    (
        "groups.manage",
        "Guruhlar, sozlamalar va premium boshqaruvi",
    ),
];
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Bu amal uchun boshqaruv ruxsatingiz yo‘q.")]
    Forbidden,
    #[error("So‘rov ma’lumotlari yaroqsiz.")]
    Invalid,
    #[error("Bu hisob faol o‘yinda. Avval o‘yinni yakunlang yoki xonani bekor qiling.")]
    ActiveGame,
    #[error(transparent)]
    Economy(#[from] EconomyError),
    #[error(transparent)]
    Room(#[from] rooms::Error),
    #[error("Boshqaruv xizmati vaqtincha mavjud emas.")]
    Database,
}
impl From<sqlx::Error> for Error {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}
pub fn owner_ids(raw: &str) -> Result<BTreeSet<i64>, Error> {
    if raw.trim().is_empty() {
        return Ok(BTreeSet::new());
    }
    let ids = raw
        .split(',')
        .map(|s| s.trim().parse::<i64>().map_err(|_| Error::Invalid))
        .collect::<Result<BTreeSet<_>, _>>()?;
    if ids.len() > 10 || ids.iter().any(|id| *id <= 0 || *id > 4_503_599_627_370_495) {
        return Err(Error::Invalid);
    }
    Ok(ids)
}
#[derive(Serialize)]
pub struct Access {
    pub is_owner: bool,
    pub permissions: Vec<String>,
}
impl Access {
    fn allows(&self, p: &str) -> bool {
        self.is_owner || self.permissions.iter().any(|v| v == p)
    }
}
pub async fn access(pool: &PgPool, owners: &BTreeSet<i64>, actor: i64) -> Result<Access, Error> {
    let permissions = if owners.contains(&actor) {
        PERMISSIONS.iter().map(|(p, _)| p.to_string()).collect()
    } else {
        sqlx::query_scalar(
            "SELECT permissions FROM mafia.administrators WHERE owner=$1 AND enabled",
        )
        .bind(actor)
        .fetch_optional(pool)
        .await?
        .unwrap_or_default()
    };
    Ok(Access {
        is_owner: owners.contains(&actor),
        permissions,
    })
}
pub(crate) async fn require(
    tx: &mut Transaction<'_, Postgres>,
    owners: &BTreeSet<i64>,
    actor: i64,
    permission: &str,
) -> Result<(), Error> {
    if owners.contains(&actor) {
        return Ok(());
    }
    if permission == "administrators.manage" {
        return Err(Error::Forbidden);
    }
    let permissions: Vec<String> = sqlx::query_scalar(
        "SELECT permissions FROM mafia.administrators WHERE owner=$1 AND enabled FOR SHARE",
    )
    .bind(actor)
    .fetch_optional(&mut **tx)
    .await?
    .unwrap_or_default();
    if !permissions.iter().any(|p| p == permission) {
        return Err(Error::Forbidden);
    }
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomSettings {
    pub registration_open: bool,
    pub night_seconds: u32,
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    pub reveal_roles: bool,
    pub anonymous_votes: bool,
    pub afk_limit: u16,
}
impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            registration_open: true,
            night_seconds: 60,
            discussion_seconds: 90,
            vote_seconds: 45,
            reveal_roles: true,
            anonymous_votes: false,
            afk_limit: 3,
        }
    }
}
impl RoomSettings {
    fn valid(&self) -> bool {
        [
            self.night_seconds,
            self.discussion_seconds,
            self.vote_seconds,
        ]
        .iter()
        .all(|v| (10..=600).contains(v))
            && self.afk_limit <= 10
    }
}
pub async fn room_settings(tx: &mut Transaction<'_, Postgres>) -> Result<RoomSettings, Error> {
    let v: Option<Value> =
        sqlx::query_scalar("SELECT value FROM mafia.app_settings WHERE key='rooms'")
            .fetch_optional(&mut **tx)
            .await?;
    v.map(|v| serde_json::from_value(v).map_err(|_| Error::Database))
        .unwrap_or_else(|| Ok(RoomSettings::default()))
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Mutation {
    RequestRefund {
        order_id: String,
    },
    AddVirtualPlayers {
        code: String,
        count: usize,
    },
    SetChatSettings {
        settings: crate::chat::Settings,
    },
    SetChatMute {
        code: String,
        target: i64,
        muted: bool,
    },
    DeleteChatMessage {
        message_id: i64,
    },
    SetFeature {
        code: String,
        enabled: bool,
    },
    SetVoiceSettings {
        settings: crate::voice::Settings,
    },
    SetVoiceMute {
        code: String,
        target: i64,
        muted: bool,
    },
    SetRequiredChannel {
        chat_id: i64,
        title: String,
        join_url: String,
        active: bool,
    },
    CreateBroadcast {
        message: String,
        audience: String,
    },
    StartBroadcast {
        campaign: i64,
    },
    PauseBroadcast {
        campaign: i64,
        paused: bool,
    },
    CancelBroadcast {
        campaign: i64,
    },
    SetGroup {
        chat_id: i64,
        settings: crate::groups::Settings,
        active: bool,
        premium_until: i64,
    },
    CancelTrade {
        offer_id: i64,
    },
    SetAdmin {
        target: i64,
        enabled: bool,
        permissions: Vec<String>,
    },
    SetUserActive {
        target: i64,
        active: bool,
    },
    AdjustWallet {
        target: i64,
        currency: Currency,
        delta: i64,
    },
    AdjustInventory {
        target: i64,
        code: String,
        delta: i32,
    },
    SetVip {
        target: i64,
        until: i64,
        permanent: bool,
    },
    CancelRoom {
        code: String,
    },
    RemoveFromRoom {
        code: String,
        target: i64,
    },
    SetRoomSettings {
        settings: RoomSettings,
    },
    SetProduct {
        code: String,
        price: i64,
        enabled: bool,
    },
    SetSocialSettings {
        settings: crate::settings::Social,
    },
    EndCouple {
        target: i64,
    },
    RenameFamily {
        family_id: i64,
        name: String,
    },
    RemoveFamilyMember {
        target: i64,
    },
    CloseFamily {
        family_id: i64,
    },
    StartSeason {
        name: String,
    },
    SetBunkerSettings {
        settings: crate::bunker_catalog::Settings,
    },
}
impl Mutation {
    fn permission(&self) -> &'static str {
        match self {
            Self::RequestRefund { .. } => "payments.refund",
            Self::AddVirtualPlayers { .. } => "rooms.manage",
            Self::SetChatSettings { .. }
            | Self::SetChatMute { .. }
            | Self::DeleteChatMessage { .. } => "chat.manage",
            Self::SetFeature { .. } => "features.manage",
            Self::SetVoiceSettings { .. } | Self::SetVoiceMute { .. } => "voice.manage",
            Self::SetRequiredChannel { .. } => "subscriptions.manage",
            Self::CreateBroadcast { .. }
            | Self::StartBroadcast { .. }
            | Self::PauseBroadcast { .. }
            | Self::CancelBroadcast { .. } => "broadcast.manage",
            Self::CancelTrade { .. } => "economy.manage",
            Self::SetGroup { .. } => "groups.manage",
            Self::SetAdmin { .. } => "administrators.manage",
            Self::SetUserActive { .. } => "users.manage",
            Self::AdjustWallet { .. } | Self::AdjustInventory { .. } | Self::SetVip { .. } => {
                "economy.manage"
            }
            Self::CancelRoom { .. } | Self::RemoveFromRoom { .. } => "rooms.manage",
            Self::SetRoomSettings { .. } => "settings.manage",
            Self::SetProduct { .. } => "shop.manage",
            Self::SetSocialSettings { .. } => "social.manage",
            Self::EndCouple { .. } => "couples.manage",
            Self::RenameFamily { .. }
            | Self::RemoveFamilyMember { .. }
            | Self::CloseFamily { .. } => "families.manage",
            Self::StartSeason { .. } => "league.manage",
            Self::SetBunkerSettings { .. } => "bunker.manage",
        }
    }
    fn kind(&self) -> &'static str {
        match self {
            Self::RequestRefund { .. } => "request_refund",
            Self::AddVirtualPlayers { .. } => "add_virtual_players",
            Self::SetChatSettings { .. } => "set_chat_settings",
            Self::SetChatMute { .. } => "set_chat_mute",
            Self::DeleteChatMessage { .. } => "delete_chat_message",
            Self::SetFeature { .. } => "set_feature",
            Self::SetVoiceSettings { .. } => "set_voice_settings",
            Self::SetVoiceMute { .. } => "set_voice_mute",
            Self::SetRequiredChannel { .. } => "set_required_channel",
            Self::CreateBroadcast { .. } => "create_broadcast",
            Self::StartBroadcast { .. } => "start_broadcast",
            Self::PauseBroadcast { .. } => "pause_broadcast",
            Self::CancelBroadcast { .. } => "cancel_broadcast",
            Self::CancelTrade { .. } => "cancel_trade",
            Self::SetGroup { .. } => "set_group",
            Self::SetAdmin { .. } => "set_admin",
            Self::SetUserActive { .. } => "set_user_active",
            Self::AdjustWallet { .. } => "adjust_wallet",
            Self::AdjustInventory { .. } => "adjust_inventory",
            Self::SetVip { .. } => "set_vip",
            Self::CancelRoom { .. } => "cancel_room",
            Self::RemoveFromRoom { .. } => "remove_from_room",
            Self::SetRoomSettings { .. } => "set_room_settings",
            Self::SetProduct { .. } => "set_product",
            Self::SetSocialSettings { .. } => "set_social_settings",
            Self::EndCouple { .. } => "end_couple",
            Self::RenameFamily { .. } => "rename_family",
            Self::RemoveFamilyMember { .. } => "remove_family_member",
            Self::CloseFamily { .. } => "close_family",
            Self::StartSeason { .. } => "start_season",
            Self::SetBunkerSettings { .. } => "set_bunker_settings",
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub reason: String,
    pub mutation: Mutation,
}
pub async fn mutate(
    pool: &PgPool,
    owners: &BTreeSet<i64>,
    actor: i64,
    key: &str,
    req: Request,
) -> Result<Value, Error> {
    let reason = req.reason.trim();
    if !economy::valid_request_key(key)
        || !(5..=500).contains(&reason.chars().count())
        || reason.chars().any(char::is_control)
    {
        return Err(Error::Invalid);
    }
    let mut tx = pool.begin().await?;
    require(&mut tx, owners, actor, req.mutation.permission()).await?;
    // Serialize the actor's duplicate requests without locking arbitrary user rows.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("mafia:admin:{actor}"))
        .execute(&mut *tx)
        .await?;
    let payload = json!({"mutation":req.mutation,"reason":reason});
    if let Some(r) = sqlx::query(
        "SELECT payload,result FROM mafia.admin_audit WHERE actor=$1 AND request_key=$2",
    )
    .bind(actor)
    .bind(key)
    .fetch_optional(&mut *tx)
    .await?
    {
        if r.try_get::<Value, _>("payload")? != payload {
            return Err(Error::Economy(EconomyError::Conflict));
        }
        let mut result: Value = r.try_get("result")?;
        result["replayed"] = json!(true);
        return Ok(result);
    }
    let mut details = Value::Null;
    match &req.mutation {
        Mutation::RequestRefund { order_id } => {
            details = crate::refunds::request(&mut tx, actor, order_id)
                .await
                .map_err(|e| match e {
                    crate::payments::Error::Database => Error::Database,
                    _ => Error::Invalid,
                })?;
        }
        Mutation::AddVirtualPlayers { code, count } => {
            crate::robots::add_in(&mut tx, actor, code, *count, key, true).await?;
        }
        Mutation::SetChatSettings { settings } => {
            if !settings.valid() {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.app_settings(key,value,updated_by) VALUES('chat',$1,$2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_by=excluded.updated_by,updated_at=now()")
                .bind(json!(settings)).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetChatMute {
            code,
            target,
            muted,
        } => {
            let room:Option<i64>=sqlx::query_scalar("SELECT r.id FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id WHERE r.code=$1 AND m.owner=$2 AND m.active AND r.phase NOT IN ('finished','cancelled')")
                .bind(code).bind(target).fetch_optional(&mut *tx).await?;
            let room = room.ok_or(Error::Invalid)?;
            if *muted {
                sqlx::query("INSERT INTO mafia.chat_mutes(room_id,owner,muted_by) VALUES($1,$2,$3) ON CONFLICT(room_id,owner) DO UPDATE SET muted_by=excluded.muted_by").bind(room).bind(target).bind(actor).execute(&mut *tx).await?;
            } else {
                sqlx::query("DELETE FROM mafia.chat_mutes WHERE room_id=$1 AND owner=$2")
                    .bind(room)
                    .bind(target)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        Mutation::DeleteChatMessage { message_id } => {
            if sqlx::query("UPDATE mafia.room_messages SET deleted=true WHERE id=$1")
                .bind(message_id)
                .execute(&mut *tx)
                .await?
                .rows_affected()
                == 0
            {
                return Err(Error::Invalid);
            }
        }
        Mutation::SetFeature { code, enabled } => {
            if !crate::features::known(code) {
                return Err(Error::Invalid);
            }
            sqlx::query("UPDATE mafia.feature_flags SET enabled=$2,updated_by=$3,updated_at=now() WHERE code=$1").bind(code).bind(enabled).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetVoiceSettings { settings } => {
            if !settings.valid() {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.app_settings(key,value,updated_by) VALUES('voice',$1,$2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_by=excluded.updated_by,updated_at=now()")
                .bind(json!(settings)).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetVoiceMute {
            code,
            target,
            muted,
        } => {
            let room:Option<i64>=sqlx::query_scalar("SELECT r.id FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id WHERE r.code=$1 AND m.owner=$2 AND m.active AND r.phase NOT IN ('finished','cancelled')")
                .bind(code).bind(target).fetch_optional(&mut *tx).await?;
            let room = room.ok_or(Error::Invalid)?;
            if *muted {
                sqlx::query("INSERT INTO mafia.voice_mutes(room_id,owner,muted_by) VALUES($1,$2,$3) ON CONFLICT(room_id,owner) DO UPDATE SET muted_by=excluded.muted_by").bind(room).bind(target).bind(actor).execute(&mut *tx).await?;
            } else {
                sqlx::query("DELETE FROM mafia.voice_mutes WHERE room_id=$1 AND owner=$2")
                    .bind(room)
                    .bind(target)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        Mutation::SetRequiredChannel {
            chat_id,
            title,
            join_url,
            active,
        } => {
            if *chat_id >= 0
                || !(1..=128).contains(&title.trim().chars().count())
                || title.chars().any(char::is_control)
                || join_url.len() > 512
                || !crate::subscriptions::valid_url(join_url)
            {
                return Err(Error::Invalid);
            }
            sqlx::query(
                "SELECT singleton FROM mafia.subscription_config WHERE singleton FOR UPDATE",
            )
            .fetch_one(&mut *tx)
            .await?;
            let n: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM mafia.required_channels WHERE active AND chat_id<>$1",
            )
            .bind(chat_id)
            .fetch_one(&mut *tx)
            .await?;
            if *active && n >= 20 {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.required_channels(chat_id,title,join_url,active) VALUES($1,$2,$3,$4) ON CONFLICT(chat_id) DO UPDATE SET title=excluded.title,join_url=excluded.join_url,active=excluded.active").bind(chat_id).bind(title.trim()).bind(join_url).bind(active).execute(&mut *tx).await?;
            sqlx::query("UPDATE mafia.subscription_config SET revision=revision+1 WHERE singleton")
                .execute(&mut *tx)
                .await?;
        }
        Mutation::CreateBroadcast { message, audience } => {
            if !crate::broadcast::valid_text(message)
                || !["users", "groups"].contains(&audience.as_str())
            {
                return Err(Error::Invalid);
            }
            let id:i64=sqlx::query_scalar("INSERT INTO mafia.broadcasts(created_by,message,audience) VALUES($1,$2,$3) RETURNING id").bind(actor).bind(message.trim()).bind(audience).fetch_one(&mut *tx).await?;
            details = json!({"campaign":id});
        }
        Mutation::StartBroadcast { campaign } => {
            let n = sqlx::query(
                "UPDATE mafia.broadcasts SET status='queued' WHERE id=$1 AND status='draft'",
            )
            .bind(campaign)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if n != 1 {
                return Err(Error::Invalid);
            }
        }
        Mutation::PauseBroadcast { campaign, paused } => {
            sqlx::query("UPDATE mafia.broadcasts SET paused=$2 WHERE id=$1 AND status IN ('queued','draining')").bind(campaign).bind(paused).execute(&mut *tx).await?;
        }
        Mutation::CancelBroadcast { campaign } => {
            sqlx::query(
                "UPDATE mafia.broadcasts SET status='cancelled' WHERE id=$1 AND status<>'sent'",
            )
            .bind(campaign)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE mafia.deliveries SET failed_at=now() WHERE campaign_id=$1 AND delivered_at IS NULL AND failed_at IS NULL").bind(campaign).execute(&mut *tx).await?;
        }
        Mutation::SetGroup {
            chat_id,
            settings,
            active,
            premium_until,
        } => {
            if *chat_id >= 0
                || !settings.valid()
                || *premium_until < 0
                || *premium_until > unix_now() + 315360000
            {
                return Err(Error::Invalid);
            }
            let n=sqlx::query("UPDATE mafia.groups SET settings=$2,active=$3,premium_until=$4,updated_at=now() WHERE chat_id=$1").bind(chat_id).bind(json!(settings)).bind(active).bind(premium_until).execute(&mut *tx).await?.rows_affected();
            if n != 1 {
                return Err(Error::Invalid);
            }
        }
        Mutation::CancelTrade { offer_id } => {
            sqlx::query("UPDATE mafia.trade_offers SET declined=true WHERE id=$1 AND NOT accepted")
                .bind(offer_id)
                .execute(&mut *tx)
                .await?;
        }
        Mutation::SetBunkerSettings { settings } => {
            if !settings.valid() {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.app_settings(key,value,updated_by) VALUES ('bunker',$1,$2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_by=excluded.updated_by,updated_at=now()").bind(json!(settings)).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetSocialSettings { settings } => {
            if !settings.valid() {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.app_settings(key,value,updated_by) VALUES ('social',$1,$2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_by=excluded.updated_by,updated_at=now()").bind(json!(settings)).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::EndCouple { target } => {
            crate::couples::end_for(&mut tx, *target).await?;
        }
        Mutation::RenameFamily { family_id, name } => {
            let name = crate::league::family_name(name)?;
            sqlx::query("UPDATE mafia.families SET name=$2 WHERE id=$1 AND active")
                .bind(family_id)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        Mutation::RemoveFamilyMember { target } => {
            crate::league::family_leave_in(&mut tx, *target).await?;
        }
        Mutation::CloseFamily { family_id } => {
            let ids: Vec<i64> =
                sqlx::query_scalar("SELECT owner FROM mafia.family_members WHERE family_id=$1")
                    .bind(family_id)
                    .fetch_all(&mut *tx)
                    .await?;
            economy::lock_owners_allow_inactive(&mut tx, ids).await?;
            sqlx::query("UPDATE mafia.families SET active=false WHERE id=$1")
                .bind(family_id)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM mafia.family_members WHERE family_id=$1")
                .bind(family_id)
                .execute(&mut *tx)
                .await?;
        }
        Mutation::StartSeason { name } => {
            let name = name.trim();
            if !(2..=64).contains(&name.chars().count()) || name.chars().any(char::is_control) {
                return Err(Error::Invalid);
            }
            sqlx::query("SELECT pg_advisory_xact_lock(716394206)")
                .execute(&mut *tx)
                .await?;
            let start: Option<i64> = sqlx::query_scalar("SELECT max(starts_at) FROM mafia.seasons")
                .fetch_one(&mut *tx)
                .await?;
            if start.is_some_and(|s| s >= unix_now()) {
                return Err(Error::Invalid);
            }
            let days = crate::settings::social(&mut tx).await?.season_days;
            sqlx::query(
                "UPDATE mafia.seasons SET active=false,ends_at=least(ends_at,$1) WHERE active",
            )
            .bind(unix_now())
            .execute(&mut *tx)
            .await?;
            sqlx::query("INSERT INTO mafia.seasons(name,starts_at,ends_at) VALUES ($1,$2,$3)")
                .bind(name)
                .bind(unix_now())
                .bind(unix_now() + days * 86400)
                .execute(&mut *tx)
                .await?;
        }
        Mutation::SetAdmin {
            target,
            enabled,
            permissions,
        } => {
            if *target <= 0
                || *target == actor
                || owners.contains(target)
                || permissions.len() > PERMISSIONS.len()
                || permissions
                    .iter()
                    .any(|p| !PERMISSIONS.iter().any(|(code, _)| p == code))
                || permissions.iter().collect::<BTreeSet<_>>().len() != permissions.len()
            {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.administrators(owner,enabled,permissions,updated_by) VALUES ($1,$2,$3,$4) ON CONFLICT(owner) DO UPDATE SET enabled=excluded.enabled,permissions=excluded.permissions,updated_by=excluded.updated_by,updated_at=now()").bind(target).bind(enabled).bind(permissions).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetUserActive { target, active } => {
            if owners.contains(target) || *target == actor {
                return Err(Error::Forbidden);
            }
            economy::lock_owners_allow_inactive(&mut tx, [*target]).await?;
            let playing: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM mafia.room_members WHERE owner=$1 AND active)",
            )
            .bind(target)
            .fetch_one(&mut *tx)
            .await?;
            if !active && playing {
                return Err(Error::ActiveGame);
            }
            sqlx::query("UPDATE mafia.profiles SET active=$2 WHERE telegram_id=$1")
                .bind(target)
                .bind(active)
                .execute(&mut *tx)
                .await?;
            if !active {
                sqlx::query("DELETE FROM mafia.sessions WHERE owner=$1")
                    .bind(target)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        Mutation::AdjustWallet {
            target,
            currency,
            delta,
        } => {
            if *delta == 0 || delta.unsigned_abs() > 1_000_000_000 {
                return Err(Error::Invalid);
            }
            economy::lock_owners(&mut tx, [*target]).await?;
            let op = format!("admin:{actor}:{key}");
            sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$3,'admin_adjustment',$4,'{}')").bind(&op).bind(actor).bind(format!("admin:{}", crate::auth::token_hash(key))).bind(&payload).execute(&mut *tx).await?;
            economy::post(
                &mut tx,
                &op,
                *currency,
                vec![(Some(*target), *delta), (None, -*delta)],
            )
            .await?;
            economy::refresh_achievements(&mut tx, *target).await?;
        }
        Mutation::AdjustInventory {
            target,
            code,
            delta,
        } => {
            if *delta == 0
                || delta.unsigned_abs() > 10000
                || !(shop::product(code).is_some()
                    || code
                        .strip_prefix("role:")
                        .and_then(Role::from_code)
                        .is_some_and(|r| !matches!(r, Role::Civilian | Role::Hacker)))
            {
                return Err(Error::Invalid);
            }
            economy::lock_owners(&mut tx, [*target]).await?;
            economy::add_inventory(&mut tx, *target, code, *delta).await?;
        }
        Mutation::SetVip {
            target,
            until,
            permanent,
        } => {
            if !(0..=4_102_444_800).contains(until) {
                return Err(Error::Invalid);
            }
            economy::lock_owners(&mut tx, [*target]).await?;
            sqlx::query(
                "UPDATE mafia.profiles SET vip_until=$2,vip_permanent=$3 WHERE telegram_id=$1",
            )
            .bind(target)
            .bind(until)
            .bind(permanent)
            .execute(&mut *tx)
            .await?;
            economy::refresh_achievements(&mut tx, *target).await?;
        }
        Mutation::CancelRoom { code } => {
            rooms::cancel_in_transaction(&mut tx, code).await?;
        }
        Mutation::RemoveFromRoom { code, target } => {
            rooms::remove_in_transaction(&mut tx, code, *target).await?;
        }
        Mutation::SetRoomSettings { settings } => {
            if !settings.valid() {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.app_settings(key,value,updated_by) VALUES ('rooms',$1,$2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_by=excluded.updated_by,updated_at=now()").bind(json!(settings)).bind(actor).execute(&mut *tx).await?;
        }
        Mutation::SetProduct {
            code,
            price,
            enabled,
        } => {
            if shop::product(code).is_none() || !(1..=1_000_000_000).contains(price) {
                return Err(Error::Invalid);
            }
            sqlx::query("INSERT INTO mafia.shop_overrides(code,price,enabled,updated_by) VALUES ($1,$2,$3,$4) ON CONFLICT(code) DO UPDATE SET price=excluded.price,enabled=excluded.enabled,updated_by=excluded.updated_by,updated_at=now()").bind(code).bind(price).bind(enabled).bind(actor).execute(&mut *tx).await?;
        }
    }
    let result = json!({"ok":true,"replayed":false,"at":unix_now(),"details":details});
    sqlx::query("INSERT INTO mafia.admin_audit(actor,request_key,action,reason,payload,result) VALUES ($1,$2,$3,$4,$5,$6)").bind(actor).bind(key).bind(req.mutation.kind()).bind(reason).bind(payload).bind(&result).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn read(
    pool: &PgPool,
    owners: &BTreeSet<i64>,
    actor: i64,
    section: &str,
    q: &str,
) -> Result<Value, Error> {
    if q.len() > 64 {
        return Err(Error::Invalid);
    }
    let access = access(pool, owners, actor).await?;
    let permission = match section {
        "overview" => "overview.read",
        "users" => "users.read",
        "rooms" => "rooms.read",
        "refunds" => "payments.refund",
        "payments" => "payments.read",
        "audit" => "audit.read",
        "settings" => "settings.manage",
        "shop" => "shop.manage",
        "administrators" => "administrators.manage",
        "economy" => "economy.manage",
        "trades" => "economy.manage",
        "moderation" => "users.manage",
        "room_controls" => "rooms.manage",
        "social" => "social.manage",
        "league" => "league.read",
        "season_controls" => "league.manage",
        "families" => "families.manage",
        "couples" => "couples.read",
        "couple_controls" => "couples.manage",
        "bunker" => "bunker.manage",
        "bunker_default" => "bunker.manage",
        "groups" => "groups.manage",
        "subscriptions" => "subscriptions.manage",
        "broadcasts" => "broadcast.manage",
        "voice" => "voice.manage",
        "features" => "features.manage",
        "chat" => "chat.manage",
        _ => return Err(Error::Invalid),
    };
    if !access.allows(permission) {
        return Err(Error::Forbidden);
    }
    // All queries return allowlisted fields. Never return auth sessions, tokens,
    // database URLs, private room snapshots, or unrevealed roles.
    let value=match section {
        "bunker_default"=>json!(crate::bunker_catalog::observed_catalog()?),
        "chat"=>json!({"settings":crate::chat::settings(pool).await?,"messages":sqlx::query_scalar::<_,Value>("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT m.id::text,r.code,m.owner::text AS sender,p.display_name,m.body,m.created_at FROM mafia.room_messages m JOIN mafia.rooms r ON r.id=m.room_id JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE m.channel=1 AND NOT m.deleted ORDER BY m.id DESC LIMIT 100) t").fetch_one(pool).await?,"mutes":sqlx::query_scalar::<_,Value>("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT r.code,m.owner::text AS target,p.display_name FROM mafia.chat_mutes m JOIN mafia.rooms r ON r.id=m.room_id JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE r.phase NOT IN ('finished','cancelled') ORDER BY r.id,m.owner LIMIT 100) t").fetch_one(pool).await?}),
        "features"=>crate::features::list(pool).await?,
        "voice"=>json!({"settings":crate::voice::settings(pool).await?,"mutes":sqlx::query_scalar::<_,Value>("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT r.code,m.owner::text AS target,p.display_name,m.muted_by::text FROM mafia.voice_mutes m JOIN mafia.rooms r ON r.id=m.room_id JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE r.phase NOT IN ('finished','cancelled') ORDER BY r.id,m.owner LIMIT 100) t").fetch_one(pool).await?}),
        "subscriptions"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT chat_id::text AS id,title,join_url,active FROM mafia.required_channels ORDER BY chat_id) t").fetch_one(pool).await?,
        "broadcasts"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT b.id,b.message,b.audience,b.status,b.paused,b.created_at,(SELECT count(*) FROM mafia.deliveries d WHERE d.campaign_id=b.id) AS queued,(SELECT count(*) FROM mafia.deliveries d WHERE d.campaign_id=b.id AND d.delivered_at IS NOT NULL) AS delivered,(SELECT count(*) FROM mafia.deliveries d WHERE d.campaign_id=b.id AND d.failed_at IS NOT NULL) AS failed FROM mafia.broadcasts b ORDER BY b.id DESC LIMIT 100) t").fetch_one(pool).await?,
        "groups"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT chat_id::text AS id,title,active,premium_until,settings FROM mafia.groups ORDER BY updated_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "trades"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT o.id,r.code AS room,o.seller::text,o.buyer::text,o.item_code,o.currency,o.price,o.expires_at,o.accepted,o.declined FROM mafia.trade_offers o JOIN mafia.rooms r ON r.id=o.room_id ORDER BY o.id DESC LIMIT 100) t").fetch_one(pool).await?,
        "overview"=>sqlx::query_scalar("SELECT jsonb_build_object('users',(SELECT count(*) FROM mafia.profiles),'active_users',(SELECT count(*) FROM mafia.profiles WHERE active),'admins',(SELECT count(*) FROM mafia.administrators WHERE enabled),'live_rooms',(SELECT count(*) FROM mafia.rooms WHERE phase NOT IN ('lobby','finished','cancelled')),'lobbies',(SELECT count(*) FROM mafia.rooms WHERE phase='lobby'),'finished_games',(SELECT count(*) FROM mafia.rooms WHERE phase='finished'),'paid_orders',(SELECT count(*) FROM mafia.payment_orders WHERE status='paid'),'stars',(SELECT coalesce(sum(stars),0) FROM mafia.payment_orders WHERE status='paid'))").fetch_one(pool).await?,
        "users"=>{let pattern=format!("%{}%",q.replace(['%','_','\\'],""));
            sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT p.telegram_id::text AS id,p.display_name,p.telegram_username AS username,p.active,p.games_played,p.games_won,p.vip_until,p.vip_permanent,coalesce(sc.balance,0) AS sc,coalesce(d.balance,0) AS diamond FROM mafia.profiles p LEFT JOIN mafia.accounts sc ON sc.owner=p.telegram_id AND sc.currency='sc' LEFT JOIN mafia.accounts d ON d.owner=p.telegram_id AND d.currency='diamond' WHERE p.telegram_id::text=$1 OR p.display_name ILIKE $2 OR p.telegram_username ILIKE $2 ORDER BY p.created_at DESC LIMIT 100) t").bind(q).bind(pattern).fetch_one(pool).await?},
        "rooms"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT r.code,r.owner::text,r.mode,r.capacity,r.visibility,r.phase,r.started_at,(SELECT count(*) FROM mafia.room_members m WHERE m.room_id=r.id AND m.active) AS players FROM mafia.rooms r ORDER BY r.created_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "refunds"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT r.id,r.order_id,r.requested_by::text,r.status,r.reserved,r.created_at,r.updated_at FROM mafia.refund_requests r ORDER BY r.id DESC LIMIT 100) t").fetch_one(pool).await?,
        "payments"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT id,owner::text,product_code,stars,reward_currency,reward_amount,status,created_at FROM mafia.payment_orders ORDER BY created_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "audit"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT id,actor::text,action,reason,payload,created_at FROM mafia.admin_audit ORDER BY id DESC LIMIT 100) t").fetch_one(pool).await?,
        "administrators"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT a.owner::text AS id,p.display_name,a.enabled,a.permissions,a.updated_by::text,a.updated_at FROM mafia.administrators a LEFT JOIN mafia.profiles p ON p.telegram_id=a.owner ORDER BY a.updated_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "settings"=>{let mut tx=pool.begin().await?;json!(room_settings(&mut tx).await?)},
        "shop"=>{let mut products=json!(shop::PRODUCTS);for r in sqlx::query("SELECT code,price,enabled FROM mafia.shop_overrides").fetch_all(pool).await?{let code:String=r.try_get("code")?;if let Some(p)=products.as_array_mut().and_then(|p|p.iter_mut().find(|p|p["code"]==code)){p["price"]=json!(r.try_get::<i64,_>("price")?);p["enabled"]=json!(r.try_get::<bool,_>("enabled")?);}}products},
        "social"=>{let mut tx=pool.begin().await?;json!(crate::settings::social(&mut tx).await?)},
        "bunker"=>{let mut tx=pool.begin().await?;json!(crate::bunker_catalog::read(&mut tx).await?)},
        "league"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT s.id::text,s.name,s.starts_at,s.ends_at,s.active,(SELECT count(*) FROM mafia.game_results r WHERE r.season_id=s.id AND r.counted) AS counted_games FROM mafia.seasons s ORDER BY s.starts_at DESC LIMIT 50) t").fetch_one(pool).await?,
        "families"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT f.id::text,f.name,f.owner::text,f.active,(SELECT count(*) FROM mafia.family_members m WHERE m.family_id=f.id) AS members FROM mafia.families f ORDER BY f.created_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "couples"=>sqlx::query_scalar("SELECT coalesce(jsonb_agg(t),'[]') FROM (SELECT c.id::text,c.first_owner::text,c.second_owner::text,a.display_name AS first_name,b.display_name AS second_name,c.created_at,c.ended_at FROM mafia.couples c JOIN mafia.profiles a ON a.telegram_id=c.first_owner JOIN mafia.profiles b ON b.telegram_id=c.second_owner ORDER BY c.created_at DESC LIMIT 100) t").fetch_one(pool).await?,
        "economy"|"moderation"|"room_controls"|"season_controls"|"couple_controls"=>json!({}),
        _=>return Err(Error::Invalid)
    };
    Ok(json!({"section":section,"data":value,"permissions":PERMISSIONS,"access":access}))
}
