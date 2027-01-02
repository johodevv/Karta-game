//! Database-serialized rooms. Snapshots and all economic effects commit together.
//! No production token, database, or Telegram worker is required by this module.
use crate::room_game::{Game, Phase};
use crate::{
    auth::unix_now,
    economy::{self, EconomyError},
};
use mafia_core::{
    city::{self, Action, Chance, Change, Effect, Role, Rules},
    shop::{self, Currency},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgRow};
use std::collections::BTreeMap;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Subscription(String),
    #[error("Xona topilmadi yoki unga kirish huquqingiz yo‘q.")]
    NotFound,
    #[error("Xona ma’lumotlari yoki amal yaroqsiz.")]
    Invalid,
    #[error("Xona to‘la yoki siz boshqa faol xonadasiz.")]
    Occupied,
    #[error("Faqat xona egasi o‘yinni boshlay oladi.")]
    Owner,
    #[error("Bu o‘yin turi hali sinovga tayyor emas.")]
    Unavailable,
    #[error(transparent)]
    Game(#[from] city::Error),
    #[error(transparent)]
    Bunker(#[from] mafia_core::bunker::Error),
    #[error(transparent)]
    Economy(#[from] EconomyError),
    #[error("Xona vaqtincha mavjud emas.")]
    Database,
}
impl From<sqlx::Error> for Error {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}
pub struct Random;
impl Chance for Random {
    fn pick(&mut self, upper: u32) -> u32 {
        rand::random_range(0..upper.max(1))
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
    pub mode: String,
    pub capacity: usize,
    pub visibility: String,
}

fn checked_code(code: &str) -> Result<&str, Error> {
    if code.len() != 8
        || !code
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_lowercase())
    {
        return Err(Error::Invalid);
    }
    Ok(code)
}
async fn load(tx: &mut Transaction<'_, Postgres>, code: &str) -> Result<(PgRow, Game), Error> {
    let row = sqlx::query("SELECT * FROM mafia.rooms WHERE code=$1 FOR UPDATE")
        .bind(checked_code(code)?)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::NotFound)?;
    let mode: String = row.try_get("mode")?;
    let game = Game::restore(&mode, row.try_get("snapshot")?)?;
    Ok((row, game))
}
async fn member(tx: &mut Transaction<'_, Postgres>, room: i64, owner: i64) -> Result<(), Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.room_members WHERE room_id=$1 AND owner=$2)",
    )
    .bind(room)
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    if !exists {
        return Err(Error::NotFound);
    }
    Ok(())
}
async fn hydrate(tx: &mut Transaction<'_, Postgres>, game: &mut Game) -> Result<(), Error> {
    let ids = game.players().map(|p| p.id).collect::<Vec<_>>();
    economy::lock_owners(tx, ids.iter().copied()).await?;
    for owner in ids {
        let mut items = BTreeMap::new();
        let mut queue = Vec::new();
        for row in sqlx::query("SELECT item_code,quantity FROM mafia.inventory WHERE owner=$1 AND quantity>0 ORDER BY item_code").bind(owner).fetch_all(&mut **tx).await? {
            let code:String=row.try_get("item_code")?; let quantity:i32=row.try_get("quantity")?;
            if let Some(role) = code.strip_prefix("role:").and_then(Role::from_code) {
                queue.extend(std::iter::repeat_n(role, quantity.min(128 - queue.len() as i32).max(0) as usize));
            } else { items.insert(code, quantity); }
        }
        let mut sc = 0;
        let mut diamonds = 0;
        for r in sqlx::query("SELECT currency,balance FROM mafia.accounts WHERE owner=$1")
            .bind(owner)
            .fetch_all(&mut **tx)
            .await?
        {
            let c: String = r.try_get("currency")?;
            if c == "sc" {
                sc = r.try_get("balance")?;
            } else {
                diamonds = r.try_get("balance")?;
            }
        }
        game.hydrate(owner, items, queue, sc, diamonds)?;
    }
    Ok(())
}
async fn heartbeat(tx: &mut Transaction<'_, Postgres>, id: i64, owner: i64) -> Result<(), Error> {
    sqlx::query(
        "UPDATE mafia.room_members SET last_seen=$3 WHERE room_id=$1 AND owner=$2 AND active",
    )
    .bind(id)
    .bind(owner)
    .bind(unix_now())
    .execute(&mut **tx)
    .await?;
    Ok(())
}
pub(crate) fn action_label(code: &str) -> &str {
    match code {
        "attack" => "Hujum",
        "inspect" => "Tekshirish",
        "check_commissioner" => "Komissarni izlash",
        "heal" => "Davolash",
        "block" => "Chalg‘itish",
        "lawyer" => "Mafiyani himoyalash",
        "watch" => "Kuzatish",
        "guard" => "Qo‘riqlash",
        "interview" => "Mehmonlarni aniqlash",
        "burn" => "O‘t qo‘yish",
        "frame" => "Tuhmat",
        "diplomat" => "Diplomatik himoya",
        "gift" => "Sovg‘a",
        "steal" => "O‘g‘irlash",
        "tempt" => "Vasvasa",
        "mine" => "G‘or tanlash",
        "trade" => "Savdo taklifi",
        "hack_observe" => "Mafia nishoni",
        "hack_role" => "Haqiqiy rol",
        "hack_block" => "Amalni to‘xtatish",
        "hack_vote" => "Ovozni cheklash",
        "hack_lock" => "Tizimni qulflash",
        "vote" => "Ovoz berish",
        "revenge" => "Qasos",
        "forgive" => "Kechirish",
        "explode" => "Portlash",
        "shoot" => "Miltiqdan o‘q uzish",
        "unlock" => "50 SC to‘lab qulfni ochish",
        _ => "O‘tkazish",
    }
}
pub(crate) fn view(row: &PgRow, game: &Game, owner: i64) -> Result<Value, Error> {
    let mut value = game.view(owner);
    value["code"] = json!(row.try_get::<String, _>("code")?);
    value["mode"] = json!(row.try_get::<String, _>("mode")?);
    value["capacity"] = json!(row.try_get::<i32, _>("capacity")?);
    value["is_owner"] = json!(row.try_get::<i64, _>("owner")? == owner);
    value["practice"] = json!(row.try_get::<bool, _>("practice")?);
    value["actions"] = json!(
        game.available_actions(owner)
            .into_iter()
            .filter(|code| value["practice"] != true || *code != "trade")
            .map(|code| json!({"code":code,"label":action_label(code)}))
            .collect::<Vec<_>>()
    );
    Ok(value)
}
pub(crate) async fn peek_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
    public: bool,
) -> Result<Value, Error> {
    let (row, game) = load(tx, code).await?;
    if !public {
        member(tx, row.try_get("id")?, owner).await?;
        heartbeat(tx, row.try_get("id")?, owner).await?;
    }
    let mut value = view(&row, &game, if public { 0 } else { owner })?;
    if !public {
        attach_offers(tx, row.try_get("id")?, owner, &mut value).await?;
    }
    attach_decorations(tx, row.try_get("id")?, &mut value).await?;
    Ok(value)
}

pub async fn list(pool: &PgPool, owner: i64, mode: &str) -> Result<Value, Error> {
    if !["mafia", "bunker"].contains(&mode) {
        return Err(Error::Invalid);
    }
    let rows=sqlx::query("SELECT r.code,r.capacity,r.phase,count(m.owner) AS players FROM mafia.rooms r LEFT JOIN mafia.room_members m ON m.room_id=r.id AND m.active WHERE r.visibility='public' AND r.mode=$1 AND r.phase NOT IN ('finished','cancelled') GROUP BY r.id ORDER BY r.created_at DESC LIMIT 100").bind(mode).fetch_all(pool).await?;
    let mut rooms = Vec::new();
    let mut live = Vec::new();
    for r in rows {
        let v = json!({"code":r.try_get::<String,_>("code")?,"capacity":r.try_get::<i32,_>("capacity")?,"players":r.try_get::<i64,_>("players")?,"phase":r.try_get::<String,_>("phase")?});
        if v["phase"] == "lobby" {
            rooms.push(v);
        } else {
            live.push(v);
        }
    }
    let current:Option<String>=sqlx::query_scalar("SELECT r.code FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id WHERE m.owner=$1 AND m.active").bind(owner).fetch_optional(pool).await?;
    Ok(json!({"rooms":rooms,"live_games":live,"current_room":current}))
}
pub async fn create(pool: &PgPool, owner: i64, req: Create) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = create_in(&mut tx, owner, req, None).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn create_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    req: Create,
    group: Option<(i64, i64)>,
) -> Result<Value, Error> {
    if !["mafia", "bunker"].contains(&req.mode.as_str()) {
        return Err(Error::Unavailable);
    }
    if !(if req.mode == "bunker" { 4..=17 } else { 5..=25 }).contains(&req.capacity)
        || !["public", "private"].contains(&req.visibility.as_str())
    {
        return Err(Error::Invalid);
    }
    let mut settings = crate::admin::room_settings(tx)
        .await
        .map_err(|_| Error::Database)?;
    crate::features::require_in(tx, &req.mode).await?;
    if let Some((chat, _)) = group {
        let raw: Value =
            sqlx::query_scalar("SELECT settings FROM mafia.groups WHERE chat_id=$1 AND active")
                .bind(chat)
                .fetch_optional(&mut **tx)
                .await?
                .ok_or(Error::NotFound)?;
        let g: crate::groups::Settings = serde_json::from_value(raw).map_err(|_| Error::Invalid)?;
        settings.night_seconds = g.night_seconds;
        settings.discussion_seconds = g.discussion_seconds;
        settings.vote_seconds = g.vote_seconds;
        settings.reveal_roles = g.reveal_roles;
    }
    if !settings.registration_open {
        return Err(Error::Unavailable);
    }
    economy::lock_owners(tx, [owner]).await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.room_members WHERE owner=$1 AND active)",
    )
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    if exists && group.is_none() {
        return Err(Error::Occupied);
    }
    let name: String =
        sqlx::query_scalar("SELECT display_name FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_one(&mut **tx)
            .await?;
    let mut bunker_data = None;
    let mut game = if req.mode == "bunker" {
        let cfg = crate::bunker_catalog::read(tx).await?;
        if !cfg.enabled
            || cfg
                .catalog
                .as_ref()
                .is_none_or(|c| c.professions.len() < req.capacity)
        {
            return Err(Error::Unavailable);
        }
        bunker_data = Some(json!(cfg.catalog));
        Game::bunker(mafia_core::bunker::Rules {
            max_players: 17,
            reveal_seconds: cfg.reveal_seconds,
            discussion_seconds: cfg.discussion_seconds,
            vote_seconds: cfg.vote_seconds,
            revote_seconds: cfg.revote_seconds,
        })?
    } else {
        Game::mafia(Rules {
            night_seconds: settings.night_seconds,
            discussion_seconds: settings.discussion_seconds,
            vote_seconds: settings.vote_seconds,
            reveal_roles: settings.reveal_roles,
            anonymous_votes: settings.anonymous_votes,
            afk_limit: settings.afk_limit,
            ..Rules::default()
        })?
    };
    if group.is_none() {
        game.join(owner, name)?;
    }
    let code = hex::encode(rand::random::<[u8; 4]>()).to_uppercase();
    let row=sqlx::query("INSERT INTO mafia.rooms(code,owner,mode,capacity,visibility,snapshot,bunker_catalog,group_chat_id,telegram_bot_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING *").bind(code).bind(owner).bind(&req.mode).bind(req.capacity as i32).bind(req.visibility).bind(game.snapshot()?).bind(bunker_data).bind(group.map(|g|g.0)).bind(group.map(|g|g.1)).fetch_one(&mut **tx).await?;
    let id: i64 = row.try_get("id")?;
    if group.is_none() {
        sqlx::query("INSERT INTO mafia.room_members(room_id,owner,last_seen) VALUES ($1,$2,$3)")
            .bind(id)
            .bind(owner)
            .bind(unix_now())
            .execute(&mut **tx)
            .await?;
    }
    crate::telegram_games::notify(tx, &row, &game, &[], true).await?;
    let v = view(&row, &game, owner)?;
    Ok(v)
}
pub async fn join(pool: &PgPool, owner: i64, code: &str) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = join_in(&mut tx, owner, code).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn join_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
) -> Result<Value, Error> {
    let (row, mut game) = load(tx, code).await?;
    let id: i64 = row.try_get("id")?;
    if game.player(owner).is_some() {
        member(tx, id, owner).await?;
        heartbeat(tx, id, owner).await?;
        let v = view(&row, &game, owner)?;
        return Ok(v);
    }
    if !crate::admin::room_settings(tx)
        .await
        .map_err(|_| Error::Database)?
        .registration_open
    {
        return Err(Error::Unavailable);
    }
    crate::features::require_in(tx, game.mode()).await?;
    if game.phase != Phase::Lobby
        || game.players().count() >= row.try_get::<i32, _>("capacity")? as usize
    {
        return Err(Error::Occupied);
    }
    // Lock the entire roster in the same order as economy operations.
    let mut owners = game.players().map(|p| p.id).collect::<Vec<_>>();
    owners.push(owner);
    economy::lock_owners(tx, owners).await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.room_members WHERE owner=$1 AND active)",
    )
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    if exists {
        return Err(Error::Occupied);
    }
    let name: String =
        sqlx::query_scalar("SELECT display_name FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_one(&mut **tx)
            .await?;
    game.join(owner, name)?;
    sqlx::query("INSERT INTO mafia.room_members(room_id,owner,last_seen) VALUES ($1,$2,$3) ON CONFLICT(room_id,owner) DO UPDATE SET active=true,forfeited=false,last_seen=excluded.last_seen").bind(id).bind(owner).bind(unix_now()).execute(&mut **tx).await?;
    let change = if game.players().count() == row.try_get::<i32, _>("capacity")? as usize {
        begin_game(tx, &row, &mut game).await?
    } else {
        Change::default()
    };
    save(tx, &row, &game, change).await?;
    let v = view(&row, &game, owner)?;
    Ok(v)
}
pub async fn get(pool: &PgPool, owner: i64, code: &str) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let (row, game) = load(&mut tx, code).await?;
    let id: i64 = row.try_get("id")?;
    member(&mut tx, id, owner).await?;
    heartbeat(&mut tx, id, owner).await?;
    let mut v = view(&row, &game, owner)?;
    attach_offers(&mut tx, id, owner, &mut v).await?;
    attach_decorations(&mut tx, id, &mut v).await?;
    tx.commit().await?;
    Ok(v)
}
async fn attach_decorations(
    tx: &mut Transaction<'_, Postgres>,
    room: i64,
    value: &mut Value,
) -> Result<(), Error> {
    let rows=sqlx::query("SELECT p.telegram_id,CASE WHEN p.selected_decoration IN ('sultan','ruby','ice') AND NOT (p.vip_permanent OR p.vip_until>$2) THEN 'ordinary' ELSE p.selected_decoration END AS decoration FROM mafia.room_members m JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE m.room_id=$1").bind(room).bind(unix_now()).fetch_all(&mut **tx).await?;
    if let Some(players) = value["players"].as_array_mut() {
        for row in rows {
            let id = row.try_get::<i64, _>("telegram_id")?.to_string();
            if let Some(player) = players.iter_mut().find(|p| p["id"] == id) {
                player["decoration"] = json!(row.try_get::<String, _>("decoration")?);
            }
        }
    }
    Ok(())
}
pub(crate) async fn attach_offers(
    tx: &mut Transaction<'_, Postgres>,
    id: i64,
    owner: i64,
    v: &mut Value,
) -> Result<(), Error> {
    let offers=sqlx::query("SELECT id,item_code,currency,price FROM mafia.trade_offers WHERE room_id=$1 AND buyer=$2 AND NOT accepted AND NOT declined AND expires_at>$3 ORDER BY id DESC LIMIT 10").bind(id).bind(owner).bind(unix_now()).fetch_all(&mut **tx).await?;
    v["trade_offers"]=json!(offers.into_iter().map(|r|Ok(json!({"id":r.try_get::<i64,_>("id")?,"item":r.try_get::<String,_>("item_code")?,"currency":r.try_get::<String,_>("currency")?,"price":r.try_get::<i64,_>("price")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?);
    Ok(())
}
async fn begin_game(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    game: &mut Game,
) -> Result<Change, Error> {
    if let Some(chat) = row.try_get::<Option<i64>, _>("group_chat_id")? {
        let premium: bool =
            sqlx::query_scalar("SELECT premium_until>$2 FROM mafia.groups WHERE chat_id=$1")
                .bind(chat)
                .bind(unix_now())
                .fetch_one(&mut **tx)
                .await?;
        sqlx::query("UPDATE mafia.rooms SET reward_multiplier=$2 WHERE id=$1")
            .bind(row.try_get::<i64, _>("id")?)
            .bind(if premium { 2 } else { 1 })
            .execute(&mut **tx)
            .await?;
    }
    hydrate(tx, game).await?;
    let ids = game.players().map(|p| p.id).collect::<Vec<_>>();
    if game.mode() == "bunker" {
        let value: Option<Value> = row.try_get("bunker_catalog")?;
        let catalog: crate::bunker_catalog::Catalog =
            serde_json::from_value(value.ok_or(Error::Unavailable)?).map_err(|_| Error::Invalid)?;
        let assignment = catalog.assign(&ids)?;
        return game.start_bunker(
            assignment.packets,
            assignment.missions,
            assignment.scenario,
            unix_now(),
        );
    }
    let queues = game
        .players()
        .map(|p| (p.id, p.role_queue.clone()))
        .collect::<BTreeMap<_, _>>();
    let assignment = city::default_roster(&ids, &queues, &mut Random);
    let mut c = game.start(&assignment, unix_now(), &mut Random)?;
    for (id, role) in assignment {
        if queues.get(&id).is_some_and(|q| q.contains(&role)) {
            c.effects.push(Effect::RoleCard {
                owner: id,
                role,
                delta: -1,
            });
        }
    }
    Ok(c)
}
pub async fn start(pool: &PgPool, owner: i64, code: &str) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = start_in(&mut tx, owner, code, false).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn start_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
    controller: bool,
) -> Result<Value, Error> {
    let (row, mut game) = load(tx, code).await?;
    if row.try_get::<i64, _>("owner")? != owner && !controller {
        return Err(Error::Owner);
    }
    if game.phase == Phase::Lobby {
        let c = begin_game(tx, &row, &mut game).await?;
        save(tx, &row, &game, c).await?;
    }
    let v = view(&row, &game, owner)?;
    Ok(v)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub revision: u64,
    pub action: String,
    pub target: Option<i64>,
    pub cave: Option<u8>,
    pub item: Option<String>,
    pub card: Option<String>,
}
impl Command {
    fn parse(self) -> Result<(u64, Action), Error> {
        if self.card.is_some() {
            return Err(Error::Invalid);
        }
        let mut value = json!({"kind":self.action});
        if let Some(target) = self.target {
            value["target"] = json!(target);
        } else if self.action == "vote" {
            value["target"] = Value::Null;
        }
        if let Some(cave) = self.cave {
            value["cave"] = json!(cave);
        }
        if let Some(item) = self.item {
            value["item"] = json!(item);
        }
        let action = serde_json::from_value(value).map_err(|_| Error::Invalid)?;
        Ok((self.revision, action))
    }
}
pub async fn action(pool: &PgPool, owner: i64, code: &str, req: Command) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = action_in(&mut tx, owner, code, req, false).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn action_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
    req: Command,
    controller: bool,
) -> Result<Value, Error> {
    let revision = req.revision;
    let (row, mut game) = load(tx, code).await?;
    let id: i64 = row.try_get("id")?;
    if !(controller && req.action == "start_vote") {
        member(tx, id, owner).await?;
    }
    hydrate(tx, &mut game).await?;
    heartbeat(tx, id, owner).await?;
    let meaningful = req.action != "skip"
        && req.action != "start_vote"
        && req.action != "unlock"
        && (req.action != "vote" || req.target.is_some());
    let c = if game.mode() == "bunker" {
        game.bunker_action(
            owner,
            req,
            row.try_get::<i64, _>("owner")? == owner || controller,
            unix_now(),
        )?
    } else {
        let (_, action) = req.parse()?;
        game.act(owner, action, revision, unix_now(), &mut Random)?
    };
    if meaningful {
        sqlx::query("INSERT INTO mafia.room_choices(room_id,owner,revision) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING").bind(id).bind(owner).bind(revision as i64).execute(&mut **tx).await?;
    }
    save(tx, &row, &game, c).await?;
    let v = view(&row, &game, owner)?;
    Ok(v)
}
/// A purchased offer is its own idempotency record. The client supplies neither
/// a price nor a seller; the room lock serializes acceptance with night effects.
pub async fn trade(
    pool: &PgPool,
    owner: i64,
    code: &str,
    offer_id: i64,
    accept: bool,
) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = trade_in(&mut tx, owner, code, offer_id, accept).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn trade_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
    offer_id: i64,
    accept: bool,
) -> Result<Value, Error> {
    let (row, mut game) = load(tx, code).await?;
    let room: i64 = row.try_get("id")?;
    member(tx, room, owner).await?;
    let offer = sqlx::query(
        "SELECT * FROM mafia.trade_offers WHERE id=$1 AND room_id=$2 AND buyer=$3 FOR UPDATE",
    )
    .bind(offer_id)
    .bind(room)
    .bind(owner)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(Error::NotFound)?;
    if offer.try_get::<bool, _>("accepted")? {
        if !accept {
            return Err(Error::Invalid);
        }
        return Ok(json!({"accepted":true,"replayed":true}));
    }
    if offer.try_get::<bool, _>("declined")? {
        return if accept {
            Err(Error::Invalid)
        } else {
            Ok(json!({"accepted":false,"replayed":true}))
        };
    }
    if offer.try_get::<i64, _>("expires_at")? <= unix_now()
        || matches!(
            game.phase,
            Phase::Lobby | Phase::Finished | Phase::Cancelled
        )
    {
        return Err(Error::Invalid);
    }
    if !accept {
        sqlx::query("UPDATE mafia.trade_offers SET declined=true WHERE id=$1")
            .bind(offer_id)
            .execute(&mut **tx)
            .await?;
        return Ok(json!({"accepted":false}));
    }
    if row.try_get::<bool, _>("practice")? {
        return Err(Error::Invalid);
    }
    let seller: i64 = offer.try_get("seller")?;
    if !game.player(owner).is_some_and(|p| p.alive)
        || !game.player(seller).is_some_and(|p| p.alive)
        || owner == seller
    {
        return Err(Error::Invalid);
    }
    hydrate(tx, &mut game).await?;
    let item: String = offer.try_get("item_code")?;
    let product = shop::product(&item)
        .filter(|p| p.category != "service")
        .ok_or(Error::Invalid)?;
    let (_, _) = economy::product_quote(tx, product.code).await?;
    let currency = match offer.try_get::<String, _>("currency")?.as_str() {
        "sc" => Currency::Sc,
        "diamond" => Currency::Diamond,
        _ => return Err(Error::Invalid),
    };
    let price: i64 = offer.try_get("price")?;
    let op = format!("trade:{offer_id}");
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$1,'merchant_trade',$3,'{}')").bind(&op).bind(owner).bind(json!({"offer":offer_id,"seller":seller.to_string(),"item":item,"currency":currency,"price":price})).execute(&mut **tx).await?;
    let mut purchase = vec![(Some(owner), -price), (Some(seller), price)];
    if currency == Currency::Sc {
        purchase.extend([(Some(seller), 5), (None, -5)]);
        economy::post(tx, &op, currency, purchase).await?;
    } else {
        economy::post(tx, &op, currency, purchase).await?;
        economy::post(tx, &op, Currency::Sc, vec![(Some(seller), 5), (None, -5)]).await?;
    }
    economy::add_inventory(tx, owner, &item, 1).await?;
    economy::refresh_achievements(tx, owner).await?;
    economy::refresh_achievements(tx, seller).await?;
    sqlx::query("UPDATE mafia.trade_offers SET accepted=true WHERE id=$1")
        .bind(offer_id)
        .execute(&mut **tx)
        .await?;
    Ok(json!({"accepted":true,"replayed":false}))
}
pub async fn leave(pool: &PgPool, owner: i64, code: &str) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    leave_in(&mut tx, owner, code).await?;
    tx.commit().await?;
    Ok(())
}
pub(crate) async fn leave_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
) -> Result<(), Error> {
    let (row, mut game) = load(tx, code).await?;
    let id: i64 = row.try_get("id")?;
    member(tx, id, owner).await?;
    hydrate(tx, &mut game).await?;
    if game.player(owner).is_some_and(|p| p.alive)
        && !matches!(game.phase, Phase::Finished | Phase::Cancelled)
    {
        let c = game.leave(owner, unix_now(), &mut Random)?;
        sqlx::query("UPDATE mafia.room_members SET active=false,forfeited=true WHERE room_id=$1 AND owner=$2").bind(id).bind(owner).execute(&mut **tx).await?;
        if game.phase == Phase::Lobby
            && (row.try_get::<i64, _>("owner")? == owner || game.players().count() == 0)
        {
            game.cancel();
        }
        save(tx, &row, &game, c).await?;
    }
    Ok(())
}

async fn apply_effects(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    sequence: i64,
    effects: Vec<Effect>,
) -> Result<(), Error> {
    if effects.is_empty() {
        return Ok(());
    }
    let id: i64 = row.try_get("id")?;
    let owner: i64 = row.try_get("owner")?;
    let operation = format!("room:{id}:{sequence}");
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$1,'game_effect',$3,'{}')").bind(&operation).bind(owner).bind(json!({"room_id":id,"sequence":sequence})).execute(&mut **tx).await?;
    let mut sc = Vec::new();
    let mut diamonds = Vec::new();
    let mut items = BTreeMap::<(i64, String), i32>::new();
    for e in effects {
        match e {
            Effect::Credit {
                owner,
                currency,
                amount,
                ..
            } => {
                if amount <= 0 {
                    return Err(Error::Invalid);
                }
                let p = if currency == Currency::Sc {
                    &mut sc
                } else {
                    &mut diamonds
                };
                p.extend([(Some(owner), amount), (None, -amount)]);
            }
            Effect::Transfer {
                from,
                to,
                currency,
                amount,
                ..
            } => {
                if amount <= 0 {
                    return Err(Error::Invalid);
                }
                let p = if currency == Currency::Sc {
                    &mut sc
                } else {
                    &mut diamonds
                };
                p.extend([(Some(from), -amount), (to, amount)]);
            }
            Effect::Item { owner, code, delta } => {
                *items.entry((owner, code)).or_default() += delta;
            }
            Effect::RoleCard { owner, role, delta } => {
                *items
                    .entry((owner, format!("role:{}", role.code())))
                    .or_default() += delta;
            }
            Effect::TradeOffer {
                seller,
                buyer,
                item,
            } => {
                let p = shop::product(&item)
                    .filter(|p| p.category != "service")
                    .ok_or(Error::Invalid)?;
                let (currency, price) = match economy::product_quote(tx, p.code).await {
                    Ok(quote) => quote,
                    Err(EconomyError::Invalid) => continue, // owner disabled this product
                    Err(e) => return Err(e.into()),
                };
                if price == 0 {
                    continue;
                }
                let offer: i64 = sqlx::query_scalar("INSERT INTO mafia.trade_offers(room_id,seller,buyer,item_code,currency,price,expires_at) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id").bind(id).bind(seller).bind(buyer).bind(&item).bind(currency.code()).bind((price+1)/2).bind(unix_now()+300).fetch_one(&mut **tx).await?;
                crate::telegram_games::notify_offer(
                    tx,
                    row,
                    buyer,
                    offer,
                    &item,
                    currency.code(),
                    (price + 1) / 2,
                )
                .await?;
            }
        }
    }
    if !sc.is_empty() {
        economy::post(tx, &operation, Currency::Sc, sc).await?;
    }
    if !diamonds.is_empty() {
        economy::post(tx, &operation, Currency::Diamond, diamonds).await?;
    }
    for ((owner, code), delta) in items {
        economy::add_inventory(tx, owner, &code, delta).await?;
    }
    Ok(())
}
async fn settle(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    game: &Game,
    effects: &mut Vec<Effect>,
) -> Result<(), Error> {
    if row.try_get::<bool, _>("practice")? {
        return Ok(());
    }
    if row.try_get::<bool, _>("settled")? || game.phase != Phase::Finished {
        return Ok(());
    }
    let id: i64 = row.try_get("id")?;
    let winners = game.winners();
    let start: Option<i64> = row.try_get("started_at")?;
    let choices: i64 =
        sqlx::query_scalar("SELECT count(DISTINCT owner) FROM mafia.room_choices WHERE room_id=$1")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let eligible = start.is_some_and(|s| unix_now().saturating_sub(s) >= 120) && choices >= 4;
    for p in game.players() {
        let r = sqlx::query(
            "SELECT forfeited,last_seen FROM mafia.room_members WHERE room_id=$1 AND owner=$2",
        )
        .bind(id)
        .bind(p.id)
        .fetch_one(&mut **tx)
        .await?;
        let won = winners.contains(&p.id) && !r.try_get::<bool, _>("forfeited")?;
        let n = i64::from(won);
        let chose: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM mafia.room_choices WHERE room_id=$1 AND owner=$2)",
        )
        .bind(id)
        .bind(p.id)
        .fetch_one(&mut **tx)
        .await?;
        crate::league::record(
            tx,
            id,
            p.id,
            game.mode(),
            won,
            eligible && chose && !r.try_get::<bool, _>("forfeited")?,
        )
        .await?;
        sqlx::query("UPDATE mafia.profiles SET games_played=games_played+1,games_won=games_won+$2,xp=xp+CASE WHEN $2=1 THEN 10 ELSE 2 END,honor=honor+$2 WHERE telegram_id=$1").bind(p.id).bind(n).execute(&mut **tx).await?;
        sqlx::query("INSERT INTO mafia.stat_totals(owner,mode,played,won,streak,best_streak) VALUES ($1,$3,1,$2,$2,$2) ON CONFLICT(owner,mode) DO UPDATE SET played=mafia.stat_totals.played+1,won=mafia.stat_totals.won+excluded.won,streak=CASE WHEN excluded.won=1 THEN mafia.stat_totals.streak+1 ELSE 0 END,best_streak=greatest(mafia.stat_totals.best_streak,CASE WHEN excluded.won=1 THEN mafia.stat_totals.streak+1 ELSE 0 END)").bind(p.id).bind(n).bind(game.mode()).execute(&mut **tx).await?;
        if let Some(role) = p.initial_role {
            sqlx::query("INSERT INTO mafia.role_stats(owner,role_code,played) VALUES ($1,$2,1) ON CONFLICT(owner,role_code) DO UPDATE SET played=mafia.role_stats.played+1").bind(p.id).bind(role.code()).execute(&mut **tx).await?;
        }
        let group = row.try_get::<Option<i64>, _>("group_chat_id")?.is_some();
        if group && eligible && chose && !r.try_get::<bool, _>("forfeited")? {
            effects.push(Effect::Credit {
                owner: p.id,
                currency: Currency::Sc,
                amount: (if won { 10 } else { 2 })
                    * i64::from(row.try_get::<i32, _>("reward_multiplier")?),
                reason: "group_game_reward".into(),
            });
        } else if !group
            && eligible
            && won
            && p.alive
            && r.try_get::<i64, _>("last_seen")? >= unix_now() - 60
        {
            let slot:Option<i32>=sqlx::query_scalar("SELECT n FROM generate_series(1,3) n WHERE NOT EXISTS(SELECT 1 FROM mafia.live_rewards WHERE owner=$1 AND day=(now() AT TIME ZONE 'Asia/Tashkent')::date AND slot=n) ORDER BY n LIMIT 1").bind(p.id).fetch_optional(&mut **tx).await?;
            if let Some(slot) = slot {
                sqlx::query("INSERT INTO mafia.live_rewards(owner,day,slot,room_id) VALUES ($1,(now() AT TIME ZONE 'Asia/Tashkent')::date,$2,$3)").bind(p.id).bind(slot).bind(id).execute(&mut **tx).await?;
                effects.push(Effect::Credit {
                    owner: p.id,
                    currency: Currency::Sc,
                    amount: 10,
                    reason: "game_reward".into(),
                });
                if game.mode() == "mafia" {
                    effects.push(Effect::Item {
                        owner: p.id,
                        code: "protection".into(),
                        delta: 1,
                    });
                }
            }
        }
    }
    Ok(())
}
async fn save(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    game: &Game,
    mut c: Change,
) -> Result<(), Error> {
    let id: i64 = row.try_get("id")?;
    let sequence = row.try_get::<i64, _>("sequence")? + 1;
    settle(tx, row, game, &mut c.effects).await?;
    if !row.try_get::<bool, _>("practice")? {
        apply_effects(tx, row, sequence, c.effects).await?;
    }
    crate::telegram_games::notify(tx, row, game, &c.events, false).await?;
    for p in game.players() {
        economy::refresh_achievements(tx, p.id).await?;
    }
    let phase = serde_json::to_value(game.phase)
        .map_err(|_| Error::Invalid)?
        .as_str()
        .ok_or(Error::Invalid)?
        .to_string();
    sqlx::query("UPDATE mafia.rooms SET snapshot=$2,sequence=$3,phase=$4,deadline=$5,started_at=CASE WHEN started_at IS NULL AND $4 NOT IN ('lobby','cancelled') THEN $6 ELSE started_at END,settled=settled OR $4='finished',updated_at=now() WHERE id=$1").bind(id).bind(game.snapshot()?).bind(sequence).bind(phase).bind(game.deadline).bind(unix_now()).execute(&mut **tx).await?;
    if matches!(game.phase, Phase::Finished | Phase::Cancelled) {
        sqlx::query("UPDATE mafia.room_members SET active=false WHERE room_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
/// Multiple workers may call this safely; PostgreSQL grants a due room to one.
pub async fn tick_one(pool: &PgPool) -> Result<bool, Error> {
    tick_selected(pool, None).await
}
/// Target a single room for maintenance/isolated recovery tests. No public HTTP route.
pub async fn tick_room(pool: &PgPool, code: &str) -> Result<bool, Error> {
    tick_selected(pool, Some(checked_code(code)?)).await
}
async fn tick_selected(pool: &PgPool, code: Option<&str>) -> Result<bool, Error> {
    let mut tx = pool.begin().await?;
    let Some(row)=sqlx::query("SELECT * FROM mafia.rooms WHERE deadline<=$1 AND ($2::text IS NULL OR code=$2) ORDER BY deadline,id LIMIT 1 FOR UPDATE SKIP LOCKED").bind(unix_now()).bind(code).fetch_optional(&mut *tx).await? else {return Ok(false)};
    let mode: String = row.try_get("mode")?;
    let mut game = Game::restore(&mode, row.try_get("snapshot")?)?;
    hydrate(&mut tx, &mut game).await?;
    if let Some(c) = game.tick(unix_now(), &mut Random)? {
        save(&mut tx, &row, &game, c).await?;
    }
    tx.commit().await?;
    Ok(true)
}

pub(crate) async fn cancel_in_transaction(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
) -> Result<(), Error> {
    let (row, mut game) = load(tx, code).await?;
    if matches!(game.phase, Phase::Finished | Phase::Cancelled) {
        return Ok(());
    }
    hydrate(tx, &mut game).await?;
    let c = game.cancel();
    save(tx, &row, &game, c).await
}

pub(crate) async fn remove_in_transaction(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
    target: i64,
) -> Result<(), Error> {
    let (row, mut game) = load(tx, code).await?;
    if matches!(game.phase, Phase::Finished | Phase::Cancelled) {
        return Err(Error::Invalid);
    }
    member(tx, row.try_get("id")?, target).await?;
    hydrate(tx, &mut game).await?;
    let c = game.leave(target, unix_now(), &mut Random)?;
    sqlx::query(
        "UPDATE mafia.room_members SET active=false,forfeited=true WHERE room_id=$1 AND owner=$2",
    )
    .bind(row.try_get::<i64, _>("id")?)
    .bind(target)
    .execute(&mut **tx)
    .await?;
    if game.phase == Phase::Lobby
        && (game.players().count() == 0 || row.try_get::<i64, _>("owner")? == target)
    {
        game.cancel();
    }
    save(tx, &row, &game, c).await
}
