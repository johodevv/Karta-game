//! Classic Telegram transport backed by the same persistent room engine.
//! No public endpoint accepts Telegram update objects or authority flags.
use crate::{
    auth, delivery, i18n,
    room_game::Game,
    rooms::{self, Command, Error},
    telegram::Telegram,
};
use mafia_core::city::Event;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgRow};

fn button(text: &str, data: String) -> Value {
    json!({"text":text,"callback_data":data})
}
fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
fn cut(s: &str) -> String {
    s.chars().take(3900).collect()
}
fn link(code: &str, join: bool) -> Value {
    let name = std::env::var("MAFIA_BOT_USERNAME").unwrap_or_default();
    if (5..=32).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        json!({"text":if join{"Qo‘shilish"}else{"Kartalarim / Rolim"},"url":format!("https://t.me/{name}?start={}_{code}",if join{"join"}else{"room"})})
    } else {
        button(
            if join {
                "Qo‘shilish"
            } else {
                "Kartalarim / Rolim"
            },
            format!("{}|{code}", if join { "j" } else { "q" }),
        )
    }
}
fn public_prompt(v: &Value) -> Value {
    let code = text(&v["code"]);
    let phase = text(&v["phase"]);
    let roster = v["players"].as_array().cloned().unwrap_or_default();
    let alive = roster.iter().filter(|p| p["alive"] != false).count();
    let names = roster
        .iter()
        .map(|p| {
            let cards = p["cards"]
                .as_array()
                .map(|cs| {
                    cs.iter()
                        .map(|c| format!("{}: {}", text(&c["label"]), text(&c["value"])))
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_default();
            format!(
                "{} {}{}{}",
                if p["alive"] == false { "✝" } else { "•" },
                text(&p["name"]),
                p["role"]
                    .as_str()
                    .map(|r| format!(" — {r}"))
                    .unwrap_or_default(),
                if cards.is_empty() {
                    String::new()
                } else {
                    format!("\n{cards}")
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut body = format!(
        "🎭 {} · {}\n{} tirik · {}/{} ishtirokchi\n{}",
        text(&v["mode"]),
        phase,
        alive,
        roster.len(),
        v["capacity"],
        names
    );
    if let Some(title) = v["scenario"]["title"].as_str() {
        body.push_str(&format!(
            "\n\n{title}\n{}",
            text(&v["scenario"]["description"])
        ));
    }
    if phase == "lobby" {
        body.push_str("\n\nKamida Mafia uchun 5, Bunker uchun 4 kishi. To‘lganda avtomatik boshlanadi. /players · /leave");
    }
    if v["practice"] == true {
        body.push_str("\n\n🤖 Mashq partiyasi: balans, buyum va reyting o‘zgarmaydi.");
    }
    let mut rows = Vec::new();
    if phase == "lobby" {
        rows.push(vec![link(code, true)]);
        rows.push(vec![button("Boshlash", format!("s|{code}"))]);
    } else if !["finished", "cancelled"].contains(&phase) {
        rows.push(vec![link(code, false)]);
    }
    if phase == "discussion" && v["mode"] == "bunker" {
        rows.push(vec![button(
            "Ovozga o‘tish · admin",
            format!("e|{code}|{}", v["revision"].as_u64().unwrap_or(0)),
        )]);
    }
    if let Some(w) = v.get("winner").filter(|w| !w.is_null()) {
        body.push_str(&format!("\nNatija: {w}"));
    }
    if let Some(w) = v["outcome"].as_str() {
        body.push_str(&format!("\nNatija: {w}"));
    }
    json!({"text":body,"reply_markup":{"inline_keyboard":rows}})
}
#[cfg(test)]
fn private_prompt(v: &Value) -> Value {
    private_prompt_in(v, "uz")
}
fn private_prompt_in(v: &Value, language: &str) -> Value {
    let code = text(&v["code"]);
    let rev = v["revision"].as_u64().unwrap_or(0);
    let mut body = format!(
        "🎭 {} · {}\n{}",
        i18n::text(language, text(&v["mode"])),
        i18n::text(language, text(&v["phase"])),
        code
    );
    if let Some(role) = v["own_role"].as_str() {
        let role = mafia_core::catalog::Catalog::load()
            .map(|catalog| i18n::role_name(language, &catalog, role))
            .unwrap_or_else(|_| role.to_string());
        body.push_str(&i18n::format(
            language,
            "\nSizning rolingiz: {role}",
            &[("role", &role)],
        ));
    }
    if let Some(team) = v["teammates"].as_array().filter(|a| !a.is_empty()) {
        let names = team
            .iter()
            .map(|id| {
                v["players"]
                    .as_array()
                    .and_then(|ps| ps.iter().find(|p| p["id"] == *id))
                    .map(|p| text(&p["name"]))
                    .unwrap_or("")
            })
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&i18n::format(
            language,
            "\nMafia sheriklari: {names}",
            &[("names", &names)],
        ));
    }
    let mut rows = Vec::new();
    if let Some(cards) = v["own_cards"].as_array() {
        for c in cards {
            body.push_str(&format!(
                "\n{} · {} {}",
                text(&c["label"]),
                text(&c["value"]),
                if c["revealed"] == true {
                    "🔓"
                } else {
                    "🔒"
                }
            ));
            if v["can_reveal"] == true && c["revealed"] != true {
                rows.push(vec![button(
                    text(&c["label"]),
                    format!("x|{code}|{rev}|reveal|{}", text(&c["code"])),
                )]);
            }
        }
    }
    if let Some(actions) = v["actions"].as_array() {
        for a in actions {
            let action = a.as_str().unwrap_or_else(|| text(&a["code"]));
            let label = a["label"]
                .as_str()
                .unwrap_or_else(|| rooms::action_label(action));
            rows.push(vec![button(
                &i18n::text(language, label),
                format!("a|{code}|{rev}|{action}"),
            )]);
        }
    }
    if v["is_owner"] == true && v["phase"] == "discussion" && v["mode"] == "bunker" {
        rows.push(vec![button(
            &i18n::text(language, "Ovoz berishga o‘tish"),
            format!("x|{code}|{rev}|start_vote"),
        )]);
    }
    if let Some(offers) = v["trade_offers"].as_array() {
        for offer in offers {
            let prompt = offer_prompt_in(code, offer, language);
            body.push_str(&format!("\n\n{}", text(&prompt["text"])));
            if let Some(button_rows) = prompt["reply_markup"]["inline_keyboard"].as_array() {
                rows.extend(button_rows.iter().filter_map(|r| r.as_array().cloned()));
            }
        }
    }
    body.push_str(&i18n::text(
        language,
        "\nTanlov faqat joriy bosqichda amal qiladi. /myrole orqali qayta oching.",
    ));
    json!({"text":body,"reply_markup":{"inline_keyboard":rows}})
}
fn offer_prompt_in(code: &str, offer: &Value, language: &str) -> Value {
    let id = offer["id"].as_i64().unwrap_or(0);
    let item = text(&offer["item"]);
    let label = mafia_core::shop::product(item).map_or(item, |p| p.name);
    let label = i18n::text(language, label);
    let price = offer["price"].to_string();
    let currency = text(&offer["currency"]);
    json!({"text":i18n::format(language,"🛍 Savdogar taklifi\n{item} · {price} {currency}\nTaklif 5 daqiqa davomida va ikkala ishtirokchi tirik bo‘lsa amal qiladi.", &[("item",&label),("price",&price),("currency",currency)]),
        "reply_markup":{"inline_keyboard":[[button(&i18n::text(language,"Qabul qilish"),format!("o|{code}|{id}|accept")),button(&i18n::text(language,"Rad etish"),format!("o|{code}|{id}|decline"))]]}})
}
#[allow(clippy::too_many_arguments)]
pub(crate) async fn notify_offer(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    buyer: i64,
    id: i64,
    item: &str,
    currency: &str,
    price: i64,
) -> Result<(), Error> {
    let Some(bot) = row.try_get::<Option<i64>, _>("telegram_bot_id")? else {
        return Ok(());
    };
    let code: String = row.try_get("code")?;
    let language = i18n::language_in(tx, buyer).await?;
    delivery::enqueue(
        tx,
        bot,
        &format!("trade:{id}:offer"),
        buyer,
        offer_prompt_in(
            &code,
            &json!({"id":id,"item":item,"currency":currency,"price":price}),
            &language,
        ),
    )
    .await?;
    Ok(())
}
pub(crate) async fn notify(
    tx: &mut Transaction<'_, Postgres>,
    row: &PgRow,
    game: &Game,
    events: &[Event],
    initial: bool,
) -> Result<(), Error> {
    let (Some(chat), Some(bot)) = (
        row.try_get::<Option<i64>, _>("group_chat_id")?,
        row.try_get::<Option<i64>, _>("telegram_bot_id")?,
    ) else {
        return Ok(());
    };
    let room: i64 = row.try_get("id")?;
    let seq = row.try_get::<i64, _>("sequence")? + i64::from(!initial);
    let prefix = format!("room:{room}:{seq}");
    let virtual_ids:Vec<i64>=sqlx::query_scalar("SELECT m.owner FROM mafia.room_members m JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE m.room_id=$1 AND p.is_virtual").bind(room).fetch_all(&mut **tx).await?;
    let phase_changed = initial
        || row.try_get::<String, _>("phase")?
            != serde_json::to_value(game.phase)
                .map_err(|_| Error::Invalid)?
                .as_str()
                .unwrap_or("")
        || row.try_get::<Value, _>("snapshot")?["revision"] != json!(game.revision);
    for (i, event) in events.iter().enumerate() {
        match event {
            Event::Public { text } => {
                delivery::enqueue(
                    tx,
                    bot,
                    &format!("{prefix}:event:{i}"),
                    chat,
                    json!({"text":cut(text)}),
                )
                .await?
            }
            Event::Private { owner, text } => {
                if virtual_ids.contains(owner) {
                    continue;
                }
                delivery::enqueue(
                    tx,
                    bot,
                    &format!("{prefix}:private:{i}"),
                    *owner,
                    json!({"text":cut(text)}),
                )
                .await?
            }
            Event::Mafia { text } => {
                for p in game.players() {
                    if virtual_ids.contains(&p.id) {
                        continue;
                    }
                    if game.view(p.id)["own_side"] == "mafia" {
                        delivery::enqueue(
                            tx,
                            bot,
                            &format!("{prefix}:mafia:{i}:{}", p.id),
                            p.id,
                            json!({"text":cut(text)}),
                        )
                        .await?;
                    }
                }
            }
        }
    }
    if phase_changed || matches!(game.phase, crate::room_game::Phase::Lobby) {
        let mut v = game.view(0);
        v["code"] = json!(row.try_get::<String, _>("code")?);
        v["mode"] = json!(game.mode());
        v["capacity"] = json!(row.try_get::<i32, _>("capacity")?);
        v["practice"] = json!(row.try_get::<bool, _>("practice")?);
        delivery::enqueue(
            tx,
            bot,
            &format!("{prefix}:public"),
            chat,
            public_prompt(&v),
        )
        .await?;
        if game.phase != crate::room_game::Phase::Lobby {
            for p in game.players().filter(|p| p.alive) {
                if virtual_ids.contains(&p.id) {
                    continue;
                }
                let v = rooms::view(row, game, p.id)?;
                let language = i18n::language_in(tx, p.id).await?;
                delivery::enqueue(
                    tx,
                    bot,
                    &format!("{prefix}:prompt:{}", p.id),
                    p.id,
                    private_prompt_in(&v, &language),
                )
                .await?;
            }
        }
    }
    Ok(())
}

struct Input {
    bot: i64,
    update: i64,
    actor: i64,
    chat: i64,
    private: bool,
    code: Option<String>,
    op: String,
    args: Vec<String>,
}
fn parse(bot: i64, update: &Value) -> Option<Input> {
    let cb = &update["callback_query"];
    let m = if cb.is_object() {
        &cb["message"]
    } else {
        &update["message"]
    };
    let sender = if cb.is_object() {
        &cb["from"]
    } else {
        &m["from"]
    };
    if sender["is_bot"] == true {
        return None;
    }
    let mut input = Input {
        bot,
        update: update["update_id"].as_i64()?,
        actor: sender["id"].as_i64()?,
        chat: m["chat"]["id"].as_i64()?,
        private: m["chat"]["type"] == "private",
        code: None,
        op: String::new(),
        args: Vec::new(),
    };
    if let Some(data) = cb["data"].as_str() {
        let p = data.split('|').collect::<Vec<_>>();
        if p.len() < 2 || !["j", "q", "s", "a", "x", "t", "e", "o"].contains(&p[0]) {
            return None;
        }
        input.op = p[0].into();
        input.code = Some(p[1].into());
        input.args = p[2..].iter().map(|s| s.to_string()).collect();
    } else {
        let mut parts = text(&m["text"]).split_whitespace();
        let cmd = parts.next()?.strip_prefix('/')?.split('@').next()?;
        input.op = cmd.into();
        input.args = parts.map(str::to_owned).collect();
        if input.private && cmd == "start" {
            let arg = input.args.first()?;
            if let Some(c) = arg.strip_prefix("join_") {
                input.code = Some(c.into());
                input.op = "j".into();
            } else {
                let c = arg.strip_prefix("room_")?;
                input.code = Some(c.into());
                input.op = "q".into();
            }
        } else if ![
            "game",
            "start_game",
            "start_bunker",
            "goo_bunker",
            "stop_game",
            "stop_bunker",
            "max_bunker",
            "max",
            "settings",
            "top",
            "globaltop",
            "bot",
            "players",
            "leave",
            "myrole",
            "vote",
            "shoot",
            "allow_users",
            "decline_users",
        ]
        .contains(&cmd)
        {
            return None;
        }
    }
    Some(input)
}
fn member_status(v: &Value, actor: i64) -> bool {
    v["user"]["id"].as_i64() == Some(actor)
        && match v["status"].as_str() {
            Some("creator" | "administrator" | "member") => true,
            Some("restricted") => v["is_member"] == true,
            _ => false,
        }
}
pub async fn handle(
    bot: &Telegram,
    pool: &PgPool,
    update: &Value,
    enabled: bool,
) -> Result<bool, Error> {
    let Some(bot_id) = bot
        .id()
        .filter(|id| *id > 0 && ![8823453910, 9242607694].contains(id))
    else {
        return Err(Error::Invalid);
    };
    let Some(mut input) = parse(bot_id, update) else {
        return Ok(false);
    };
    if !enabled {
        return Ok(false);
    }
    let sender = if update["callback_query"].is_object() {
        &update["callback_query"]["from"]
    } else {
        &update["message"]["from"]
    };
    let identity: auth::TelegramIdentity =
        serde_json::from_value(sender.clone()).map_err(|_| Error::Invalid)?;
    // The transport is trusted; no HTTP endpoint can submit this identity.
    let active: Option<bool> =
        sqlx::query_scalar("SELECT active FROM mafia.profiles WHERE telegram_id=$1")
            .bind(input.actor)
            .fetch_optional(pool)
            .await?;
    match active {
        None => {
            auth::login(pool, &identity, None)
                .await
                .map_err(|_| Error::Invalid)?;
        }
        Some(false) => return Err(Error::Invalid),
        Some(true) => {}
    }

    if input.code.is_none() {
        input.code = if input.private {
            sqlx::query_scalar("SELECT r.code FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id WHERE m.owner=$1 AND m.active AND r.telegram_bot_id=$2").bind(input.actor).bind(bot_id).fetch_optional(pool).await?
        } else {
            sqlx::query_scalar("SELECT code FROM mafia.rooms WHERE group_chat_id=$1 AND phase NOT IN ('finished','cancelled') AND telegram_bot_id=$2").bind(input.chat).bind(bot_id).fetch_optional(pool).await?
        };
    }
    let group = if let Some(code) = &input.code {
        let r = sqlx::query("SELECT group_chat_id,telegram_bot_id FROM mafia.rooms WHERE code=$1")
            .bind(code)
            .fetch_optional(pool)
            .await?;
        r.and_then(|r| {
            if r.try_get::<Option<i64>, _>("telegram_bot_id")
                .ok()
                .flatten()
                == Some(bot_id)
            {
                r.try_get::<Option<i64>, _>("group_chat_id").ok().flatten()
            } else {
                None
            }
        })
    } else if !input.private {
        Some(input.chat)
    } else {
        None
    };
    let group = group.ok_or(Error::NotFound)?;
    let missing = crate::subscriptions::missing(pool, Some(bot), input.actor).await?;
    if !missing.is_empty() {
        return Err(Error::Subscription(crate::subscriptions::explanation(
            &missing,
        )));
    }
    if input.private {
        sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=true WHERE telegram_id=$1")
            .bind(input.actor)
            .execute(pool)
            .await?;
    }

    if !input.private && input.chat != group {
        return Err(Error::NotFound);
    }
    let membership = bot
        .call(
            "getChatMember",
            json!({"chat_id":group,"user_id":input.actor}),
        )
        .await
        .map_err(|_| Error::Owner)?;
    let allowed = member_status(&membership, input.actor);
    let controller = allowed
        && matches!(
            membership["status"].as_str(),
            Some("creator" | "administrator")
        );
    if controller
        && sqlx::query_scalar::<_, bool>(
            "SELECT NOT EXISTS(SELECT 1 FROM mafia.groups WHERE chat_id=$1)",
        )
        .bind(group)
        .fetch_one(pool)
        .await?
    {
        let m = &update["message"];
        crate::groups::sync(
            bot,
            pool,
            group,
            m["chat"]["title"].as_str().unwrap_or("Mafia"),
            input.actor,
        )
        .await
        .map_err(|_| Error::Owner)?;
    }
    process(pool, input, group, allowed, controller).await?;
    Ok(true)
}
async fn process(
    pool: &PgPool,
    input: Input,
    group: i64,
    member: bool,
    controller: bool,
) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO mafia.inbox(bot_id,update_id) VALUES ($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(input.bot)
    .bind(input.update)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Ok(());
    }
    sqlx::query("SAVEPOINT game_command")
        .execute(&mut *tx)
        .await?;
    let result = if member {
        dispatch(&mut tx, &input, group, controller).await
    } else {
        Err(Error::Owner)
    };
    let mut payload = match result {
        Ok(v) => v,
        Err(Error::Database | Error::Economy(crate::economy::EconomyError::Database)) => {
            return Err(Error::Database);
        }
        Err(e) => {
            sqlx::query("ROLLBACK TO SAVEPOINT game_command")
                .execute(&mut *tx)
                .await?;
            json!({"text":e.to_string()})
        }
    };
    if input.private {
        let language = i18n::language_in(&mut tx, input.actor).await?;
        if let Some(source) = payload["text"].as_str() {
            payload["text"] = json!(i18n::text(&language, source));
        }
    }
    delivery::enqueue(
        &mut tx,
        input.bot,
        &format!("update:{}:answer", input.update),
        if input.private
            || matches!(
                input.op.as_str(),
                "a" | "q" | "x" | "t" | "o" | "j" | "myrole" | "vote" | "shoot"
            )
        {
            input.actor
        } else {
            input.chat
        },
        payload,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
async fn dispatch(
    tx: &mut Transaction<'_, Postgres>,
    i: &Input,
    group: i64,
    controller: bool,
) -> Result<Value, Error> {
    let language = i18n::language_in(tx, i.actor).await?;
    // One controller command at a time, including empty lobbies.
    if !matches!(i.op.as_str(), "a" | "x" | "q" | "t" | "o") {
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(group)
            .execute(&mut **tx)
            .await?;
    }
    let g = sqlx::query("SELECT * FROM mafia.groups WHERE chat_id=$1 AND active")
        .bind(group)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::NotFound)?;
    let settings: crate::groups::Settings =
        serde_json::from_value(g.try_get("settings")?).map_err(|_| Error::Invalid)?;
    let code = i.code.as_deref().unwrap_or("");
    match i.op.as_str() {
        "bot" => {
            if !controller {
                return Err(Error::Owner);
            }
            let count = i
                .args
                .first()
                .map(|s| s.parse::<usize>())
                .transpose()
                .map_err(|_| Error::Invalid)?
                .unwrap_or(1);
            Ok(public_prompt(
                &crate::robots::add_in(
                    tx,
                    i.actor,
                    code,
                    count,
                    &format!("telegram:{}:{}", i.bot, i.update),
                    true,
                )
                .await?,
            ))
        }
        "game" | "start_bunker" => {
            if !controller && !settings.allow_users {
                return Err(Error::Owner);
            }
            let running:Option<String>=sqlx::query_scalar("SELECT code FROM mafia.rooms WHERE group_chat_id=$1 AND phase NOT IN ('finished','cancelled')").bind(group).fetch_optional(&mut **tx).await?;
            if let Some(running) = running {
                return Ok(public_prompt(
                    &rooms::peek_in(tx, i.actor, &running, true).await?,
                ));
            }
            let mode = if i.op == "game" { "mafia" } else { "bunker" };
            let mut capacity = g.try_get::<i32, _>(if mode == "mafia" {
                "mafia_capacity"
            } else {
                "bunker_capacity"
            })? as usize;
            if mode == "bunker" {
                let catalog = crate::bunker_catalog::read(tx).await?;
                capacity =
                    capacity.min(catalog.catalog.as_ref().map_or(0, |c| c.professions.len()));
                if capacity < 4 {
                    return Err(Error::Unavailable);
                }
            }
            let v = rooms::create_in(
                tx,
                i.actor,
                rooms::Create {
                    mode: mode.into(),
                    capacity,
                    visibility: "private".into(),
                },
                Some((group, i.bot)),
            )
            .await?;
            Ok(public_prompt(&v))
        }
        "s" | "start_game" | "goo_bunker" => {
            if !controller && !settings.allow_users {
                return Err(Error::Owner);
            }
            Ok(public_prompt(
                &rooms::start_in(tx, i.actor, code, true).await?,
            ))
        }
        "e" => {
            if !controller {
                return Err(Error::Owner);
            }
            let revision = i
                .args
                .first()
                .and_then(|s| s.parse().ok())
                .ok_or(Error::Invalid)?;
            let req = Command {
                revision,
                action: "start_vote".into(),
                target: None,
                cave: None,
                item: None,
                card: None,
            };
            Ok(public_prompt(
                &rooms::action_in(tx, i.actor, code, req, true).await?,
            ))
        }
        "stop_game" | "stop_bunker" => {
            if !controller {
                return Err(Error::Owner);
            }
            rooms::cancel_in_transaction(tx, code).await?;
            Ok(json!({"text":"O‘yin bekor qilindi."}))
        }
        "settings" => {
            if !controller {
                return Err(Error::Owner);
            }
            Ok(
                json!({"text":format!("⚙ Guruh sozlamalari\nMafia: {} joy · Bunker: {} joy\nTun: {} s · Muhokama: {} s · Ovoz: {} s\nBoshlash: {}\n/max 5..25 · /max_bunker 4..17 · /allow_users · /decline_users\nKengaytirilgan sozlamalar: /group",g.try_get::<i32,_>("mafia_capacity")?,g.try_get::<i32,_>("bunker_capacity")?,settings.night_seconds,settings.discussion_seconds,settings.vote_seconds,if settings.allow_users {"hamma"} else {"admin"})}),
            )
        }
        "top" | "globaltop" => {
            let rows=sqlx::query("SELECT p.display_name,count(*) FILTER(WHERE r.won)::bigint wins,count(*)::bigint played FROM mafia.game_results r JOIN mafia.profiles p ON p.telegram_id=r.owner WHERE r.counted AND p.active AND NOT p.is_virtual AND ($1::bigint IS NULL OR r.group_chat_id=$1) GROUP BY p.telegram_id ORDER BY wins DESC,played ASC,p.telegram_id LIMIT 10").bind(if i.op=="top" {Some(group)} else {None}).fetch_all(&mut **tx).await?;
            let entries = rows
                .into_iter()
                .enumerate()
                .map(|(n, r)| {
                    Ok(format!(
                        "{}. {} — {} / {}",
                        n + 1,
                        r.try_get::<String, _>("display_name")?,
                        r.try_get::<i64, _>("wins")?,
                        r.try_get::<i64, _>("played")?
                    ))
                })
                .collect::<Result<Vec<_>, sqlx::Error>>()?;
            Ok(
                json!({"text":format!("🏆 {}\nG‘alaba / hisobga olingan partiya\n{}",if i.op=="top" {"Guruh TOP 10"} else {"Global TOP 10"},if entries.is_empty(){"Hozircha natija yo‘q.".into()}else{entries.join("\n")})}),
            )
        }
        "max_bunker" | "max" => {
            if !controller {
                return Err(Error::Owner);
            }
            let bunker = i.op == "max_bunker";
            let n = i
                .args
                .first()
                .and_then(|s| s.parse::<i32>().ok())
                .filter(|n| {
                    if bunker {
                        (4..=17).contains(n)
                    } else {
                        (5..=25).contains(n)
                    }
                })
                .ok_or(Error::Invalid)?;
            sqlx::query(if bunker {
                "UPDATE mafia.groups SET bunker_capacity=$2 WHERE chat_id=$1"
            } else {
                "UPDATE mafia.groups SET mafia_capacity=$2 WHERE chat_id=$1"
            })
            .bind(group)
            .bind(n)
            .execute(&mut **tx)
            .await?;
            if !code.is_empty() {
                let state = rooms::peek_in(tx, i.actor, code, true).await?;
                if state["mode"] == if bunker { "bunker" } else { "mafia" }
                    && state["phase"] == "lobby"
                    && state["players"]
                        .as_array()
                        .is_some_and(|a| a.len() <= n as usize)
                {
                    sqlx::query("UPDATE mafia.rooms SET capacity=$2 WHERE code=$1")
                        .bind(code)
                        .bind(n)
                        .execute(&mut **tx)
                        .await?;
                }
            }
            Ok(
                json!({"text":format!("{} uchun {n} joy belgilandi. Yangi sig‘im mavjud ishtirokchilardan kam bo‘lsa yoki partiya boshlangan bo‘lsa, keyingi xonaga qo‘llanadi.",if bunker {"Bunker"}else{"Mafia"})}),
            )
        }
        "allow_users" | "decline_users" => {
            if !controller {
                return Err(Error::Owner);
            }
            let mut s = settings;
            s.allow_users = i.op == "allow_users";
            sqlx::query("UPDATE mafia.groups SET settings=$2 WHERE chat_id=$1")
                .bind(group)
                .bind(json!(s))
                .execute(&mut **tx)
                .await?;
            Ok(
                json!({"text":if s.allow_users{"O‘yinni hamma boshlashi mumkin."}else{"O‘yinni faqat guruh admini boshlaydi."}}),
            )
        }
        "j" => {
            let v = rooms::join_in(tx, i.actor, code).await?;
            Ok(private_prompt_in(&v, &language))
        }
        "q" | "myrole" | "vote" | "shoot" => Ok(private_prompt_in(
            &rooms::peek_in(tx, i.actor, code, false).await?,
            &language,
        )),
        "players" => Ok(public_prompt(
            &rooms::peek_in(tx, i.actor, code, true).await?,
        )),
        "leave" => {
            rooms::leave_in(tx, i.actor, code).await?;
            Ok(json!({"text":"O‘yindan chiqdingiz."}))
        }
        "o" => {
            if !i.private || i.args.len() != 2 {
                return Err(Error::Invalid);
            }
            let id = i.args[0]
                .parse::<i64>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or(Error::Invalid)?;
            let accept = match i.args[1].as_str() {
                "accept" => true,
                "decline" => false,
                _ => return Err(Error::Invalid),
            };
            let result = rooms::trade_in(tx, i.actor, code, id, accept).await?;
            Ok(
                json!({"text":if result["accepted"] == true {"Xarid tasdiqlandi. Buyum inventaringizga qo‘shildi."} else {"Taklif rad etildi."}}),
            )
        }
        "a" | "t" | "x" => {
            if !i.private {
                return Err(Error::Invalid);
            }
            let revision = i
                .args
                .first()
                .and_then(|v| v.parse::<u64>().ok())
                .ok_or(Error::Invalid)?;
            let action = i.args.get(1).ok_or(Error::Invalid)?;
            let v = rooms::peek_in(tx, i.actor, code, false).await?;
            if v["revision"] != revision {
                return Err(Error::Invalid);
            }
            if i.op == "a"
                && !matches!(
                    action.as_str(),
                    "skip" | "hack_observe" | "forgive" | "unlock"
                )
            {
                let mut rows = Vec::new();
                if action == "mine" {
                    for n in 1..=10 {
                        rows.push(vec![button(
                            &format!("{n}-g‘or"),
                            format!("x|{code}|{revision}|mine|{n}"),
                        )]);
                    }
                } else {
                    for p in v["players"]
                        .as_array()
                        .ok_or(Error::Invalid)?
                        .iter()
                        .filter(|p| p["alive"] != false)
                    {
                        let id = text(&p["id"]);
                        if v["mode"] == "bunker"
                            && (id == i.actor.to_string()
                                || v["candidates"]
                                    .as_array()
                                    .is_some_and(|a| !a.is_empty() && !a.contains(&p["id"])))
                        {
                            continue;
                        }
                        rows.push(vec![button(
                            text(&p["name"]),
                            format!(
                                "{}|{code}|{revision}|{action}|{id}",
                                if action == "trade" { "t" } else { "x" }
                            ),
                        )]);
                    }
                    if action == "vote" && v["mode"] != "bunker" {
                        rows.push(vec![button(
                            &i18n::text(&language, "O‘tkazish"),
                            format!("x|{code}|{revision}|vote"),
                        )]);
                    }
                }
                return Ok(
                    json!({"text":"Nishonni tanlang:","reply_markup":{"inline_keyboard":rows}}),
                );
            }
            if i.op == "t" {
                let target = i.args.get(2).ok_or(Error::Invalid)?;
                let rows = mafia_core::shop::PRODUCTS
                    .iter()
                    .filter(|p| p.category != "service")
                    .map(|p| {
                        vec![button(
                            &i18n::text(&language, p.name),
                            format!("x|{code}|{revision}|trade|{target}|{}", p.code),
                        )]
                    })
                    .collect::<Vec<_>>();
                return Ok(
                    json!({"text":"Savdo buyumini tanlang:","reply_markup":{"inline_keyboard":rows}}),
                );
            }
            let arg = i.args.get(2);
            let req = Command {
                revision,
                action: action.clone(),
                target: if ["mine", "reveal"].contains(&action.as_str()) {
                    None
                } else {
                    arg.map(|v| v.parse().map_err(|_| Error::Invalid))
                        .transpose()?
                },
                cave: if action == "mine" {
                    Some(
                        arg.ok_or(Error::Invalid)?
                            .parse()
                            .map_err(|_| Error::Invalid)?,
                    )
                } else {
                    None
                },
                card: if action == "reveal" {
                    arg.cloned()
                } else {
                    None
                },
                item: i.args.get(3).cloned(),
            };
            rooms::action_in(tx, i.actor, code, req, controller).await?;
            Ok(json!({"text":"Tanlov qabul qilindi."}))
        }
        _ => Err(Error::Invalid),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callbacks_keep_private_identity_and_never_accept_raw_roles() {
        let update = json!({"update_id":1,"callback_query":{"from":{"id":12,"is_bot":false},"message":{"chat":{"id":12,"type":"private"}},"data":"x|ABCDEF12|3|vote|13"}});
        let i = parse(9000002, &update).unwrap();
        assert_eq!(i.actor, 12);
        assert!(i.private);
        assert_eq!(i.code.as_deref(), Some("ABCDEF12"));
        assert!(!member_status(
            &json!({"user":{"id":13},"status":"creator"}),
            12
        ));
        let view = json!({"mode":"mafia","phase":"night","code":"ABCDEF12","capacity":5,"own_role":"commissioner","teammates":["13"],"players":[{"id":"12","name":"A","alive":true}],"revision":3,"actions":[]});
        assert!(
            !public_prompt(&view)["text"]
                .as_str()
                .unwrap()
                .contains("Komissar")
        );
        assert!(
            private_prompt(&view)["text"]
                .as_str()
                .unwrap()
                .contains("Komissar")
        );
    }
    #[test]
    fn private_locales_preserve_teammate_names_offer_prices_and_callback_authority() {
        let view = json!({"mode":"mafia","phase":"night","code":"ABCDEF12","own_role":"mafia","teammates":["13"],"players":[{"id":"13","name":"Profil {role}","alive":true}],"revision":7,"actions":["attack"],"trade_offers":[{"id":42,"item":"protection","price":100,"currency":"sc"}]});
        let uz = private_prompt_in(&view, "uz");
        for (language, role, action, accept) in [
            ("ru", "Ваша роль: Мафия", "Атаковать", "Принять"),
            ("en", "Your role: Mafia", "Attack", "Accept"),
        ] {
            let localized = private_prompt_in(&view, language);
            let body = localized["text"].as_str().unwrap();
            assert!(body.contains(role));
            assert!(body.contains("Profil {role}"));
            assert!(body.contains("100 sc"));
            assert_eq!(
                localized["reply_markup"]["inline_keyboard"][0][0]["text"],
                action
            );
            assert_eq!(
                localized["reply_markup"]["inline_keyboard"][1][0]["text"],
                accept
            );
            for index in 0..2 {
                assert_eq!(
                    localized["reply_markup"]["inline_keyboard"][index][0]["callback_data"],
                    uz["reply_markup"]["inline_keyboard"][index][0]["callback_data"]
                );
            }
            assert_eq!(
                localized["reply_markup"]["inline_keyboard"][1][1]["callback_data"],
                "o|ABCDEF12|42|decline"
            );
        }
    }
    #[tokio::test]
    async fn classic_group_receipts_roles_callbacks_and_restarts_are_persistent() {
        let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
            return;
        };
        assert_eq!(
            url,
            "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231"
        );
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(8)
            .connect(&url)
            .await
            .unwrap();
        crate::store::migrate(&pool).await.unwrap();
        let base = 12_000_000_000_000 + (auth::unix_now() % 1_000_000_000) * 10;
        let chat = -base;
        let bot = base + 100;
        for id in base..base + 6 {
            auth::login(
                &pool,
                &auth::TelegramIdentity {
                    id,
                    first_name: format!("ClassicFixture{id}"),
                    last_name: String::new(),
                    username: None,
                    language_code: None,
                    is_bot: false,
                },
                None,
            )
            .await
            .unwrap();
        }
        sqlx::query("INSERT INTO mafia.groups(chat_id,title,settings,mafia_capacity) VALUES ($1,'Owned classic group',$2,5)").bind(chat).bind(json!(crate::groups::Settings::default())).execute(&pool).await.unwrap();
        let make =
            |update, actor, private, code: Option<String>, op: &str, args: Vec<String>| Input {
                bot,
                update,
                actor,
                chat: if private { actor } else { chat },
                private,
                code,
                op: op.into(),
                args,
            };
        // Group controls use freshly supplied trusted transport authority.
        process(
            &pool,
            make(100, base + 1, false, None, "max", vec!["10".into()]),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        let capacity: i32 =
            sqlx::query_scalar("SELECT mafia_capacity FROM mafia.groups WHERE chat_id=$1")
                .bind(chat)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(capacity, 5);
        for (update, n, expected) in [(101, "10", 10), (102, "26", 10), (103, "5", 5)] {
            process(
                &pool,
                make(update, base, false, None, "max", vec![n.into()]),
                chat,
                true,
                true,
            )
            .await
            .unwrap();
            let capacity: i32 =
                sqlx::query_scalar("SELECT mafia_capacity FROM mafia.groups WHERE chat_id=$1")
                    .bind(chat)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert_eq!(capacity, expected);
        }
        process(
            &pool,
            make(104, base, false, None, "settings", vec![]),
            chat,
            true,
            true,
        )
        .await
        .unwrap();
        let settings:String=sqlx::query_scalar("SELECT payload->>'text' FROM mafia.deliveries WHERE bot_id=$1 AND event_key='update:104:answer'").bind(bot).fetch_one(&pool).await.unwrap();
        assert!(settings.contains("Mafia: 5 joy"));
        for (update, op) in [(105, "top"), (106, "globaltop")] {
            process(
                &pool,
                make(update, base, false, None, op, vec![]),
                chat,
                true,
                false,
            )
            .await
            .unwrap();
            let answer: String = sqlx::query_scalar(
                "SELECT payload->>'text' FROM mafia.deliveries WHERE bot_id=$1 AND event_key=$2",
            )
            .bind(bot)
            .bind(format!("update:{update}:answer"))
            .fetch_one(&pool)
            .await
            .unwrap();
            assert!(answer.contains("TOP 10"));
        }
        let (a, b) = tokio::join!(
            process(
                &pool,
                make(1, base, false, None, "game", vec![]),
                chat,
                true,
                true
            ),
            process(
                &pool,
                make(1, base, false, None, "game", vec![]),
                chat,
                true,
                true
            )
        );
        assert!(a.is_ok() && b.is_ok(), "{a:?} {b:?}");
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM mafia.rooms WHERE group_chat_id=$1")
                .bind(chat)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(count, 1);
        let code: String =
            sqlx::query_scalar("SELECT code FROM mafia.rooms WHERE group_chat_id=$1")
                .bind(chat)
                .fetch_one(&pool)
                .await
                .unwrap();
        for n in 0..5 {
            process(
                &pool,
                make(10 + n, base + n, true, Some(code.clone()), "j", vec![]),
                chat,
                true,
                false,
            )
            .await
            .unwrap();
        }
        let v = rooms::get(&pool, base, &code).await.unwrap();
        assert_eq!(v["phase"], "night");
        assert!(v["own_role"].is_string());
        let leaked:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.deliveries WHERE bot_id=$1 AND chat_id=$2 AND payload->>'text' LIKE '%Sizning rolingiz%'").bind(bot).bind(chat).fetch_one(&pool).await.unwrap();
        assert_eq!(leaked, 0);
        let prompts:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.deliveries WHERE bot_id=$1 AND chat_id>0 AND payload->>'text' LIKE '%Sizning rolingiz%'").bind(bot).fetch_one(&pool).await.unwrap();
        assert!(prompts >= 5);
        // Outsiders get a domain error acknowledgement, never private cards.
        process(
            &pool,
            make(30, base + 5, true, Some(code.clone()), "q", vec![]),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        let answer:String=sqlx::query_scalar("SELECT payload->>'text' FROM mafia.deliveries WHERE bot_id=$1 AND event_key='update:30:answer'").bind(bot).fetch_one(&pool).await.unwrap();
        assert!(!answer.contains("Sizning rolingiz"));
        let rev = v["revision"].as_u64().unwrap();
        process(
            &pool,
            make(
                31,
                base,
                true,
                Some(code.clone()),
                "x",
                vec![rev.saturating_sub(1).to_string(), "skip".into()],
            ),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        let choices:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.room_choices c JOIN mafia.rooms r ON r.id=c.room_id WHERE r.code=$1").bind(&code).fetch_one(&pool).await.unwrap();
        assert_eq!(choices, 0);
        // Owned synthetic offer exercises the Telegram adapter, not only HTTP settlement.
        let room_id: i64 = sqlx::query_scalar("SELECT id FROM mafia.rooms WHERE code=$1")
            .bind(&code)
            .fetch_one(&pool)
            .await
            .unwrap();
        let buyer = base + 1;
        let offer: i64 = sqlx::query_scalar("INSERT INTO mafia.trade_offers(room_id,seller,buyer,item_code,currency,price,expires_at) VALUES ($1,$2,$3,'protection','sc',50,$4) RETURNING id").bind(room_id).bind(base).bind(buyer).bind(auth::unix_now()+300).fetch_one(&pool).await.unwrap();
        let mut tx = pool.begin().await.unwrap();
        let row = sqlx::query("SELECT * FROM mafia.rooms WHERE id=$1 FOR UPDATE")
            .bind(room_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        notify_offer(&mut tx, &row, buyer, offer, "protection", "sc", 50)
            .await
            .unwrap();
        notify_offer(&mut tx, &row, buyer, offer, "protection", "sc", 50)
            .await
            .unwrap();
        let private = rooms::peek_in(&mut tx, buyer, &code, false).await.unwrap();
        let public = rooms::peek_in(&mut tx, base, &code, true).await.unwrap();
        assert_eq!(private["trade_offers"][0]["id"], offer);
        assert!(public.get("trade_offers").is_none());
        assert!(
            private_prompt(&private)
                .to_string()
                .contains(&format!("o|{code}|{offer}|accept"))
        );
        tx.commit().await.unwrap();
        let delivered: Vec<i64> = sqlx::query_scalar(
            "SELECT chat_id FROM mafia.deliveries WHERE bot_id=$1 AND event_key=$2",
        )
        .bind(bot)
        .bind(format!("trade:{offer}:offer"))
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(delivered, vec![buyer]);
        crate::admin::mutate(
            &pool,
            &std::collections::BTreeSet::from([base]),
            base,
            "classic-trade-funding",
            crate::admin::Request {
                reason: "Owned Telegram trade fixture".into(),
                mutation: crate::admin::Mutation::AdjustWallet {
                    target: buyer,
                    currency: mafia_core::shop::Currency::Sc,
                    delta: 100,
                },
            },
        )
        .await
        .unwrap();
        // Group callback and a forged buyer cannot authorize a purchase.
        process(
            &pool,
            make(
                40,
                buyer,
                false,
                Some(code.clone()),
                "o",
                vec![offer.to_string(), "accept".into()],
            ),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        process(
            &pool,
            make(
                41,
                base + 2,
                true,
                Some(code.clone()),
                "o",
                vec![offer.to_string(), "accept".into()],
            ),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        let accepted: bool =
            sqlx::query_scalar("SELECT accepted FROM mafia.trade_offers WHERE id=$1")
                .bind(offer)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(!accepted);
        for update in [42, 42, 43] {
            process(
                &pool,
                make(
                    update,
                    buyer,
                    true,
                    Some(code.clone()),
                    "o",
                    vec![offer.to_string(), "accept".into()],
                ),
                chat,
                true,
                false,
            )
            .await
            .unwrap();
        }
        let balance: i64 = sqlx::query_scalar(
            "SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='sc'",
        )
        .bind(buyer)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(balance, 50);
        let items: i32 = sqlx::query_scalar(
            "SELECT quantity FROM mafia.inventory WHERE owner=$1 AND item_code='protection'",
        )
        .bind(buyer)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(items, 1);
        let declined:i64=sqlx::query_scalar("INSERT INTO mafia.trade_offers(room_id,seller,buyer,item_code,currency,price,expires_at) VALUES ($1,$2,$3,'rifle','diamond',1,$4) RETURNING id").bind(room_id).bind(base).bind(buyer).bind(auth::unix_now()+300).fetch_one(&pool).await.unwrap();
        for update in [44, 45] {
            process(
                &pool,
                make(
                    update,
                    buyer,
                    true,
                    Some(code.clone()),
                    "o",
                    vec![declined.to_string(), "decline".into()],
                ),
                chat,
                true,
                false,
            )
            .await
            .unwrap();
        }
        let declined: bool =
            sqlx::query_scalar("SELECT declined FROM mafia.trade_offers WHERE id=$1")
                .bind(declined)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(declined);
        process(
            &pool,
            make(32, base + 1, false, Some(code.clone()), "stop_game", vec![]),
            chat,
            true,
            false,
        )
        .await
        .unwrap();
        assert_eq!(
            rooms::get(&pool, base, &code).await.unwrap()["phase"],
            "night"
        );
        process(
            &pool,
            make(33, base, false, Some(code.clone()), "stop_game", vec![]),
            chat,
            true,
            true,
        )
        .await
        .unwrap();
        assert_eq!(
            rooms::get(&pool, base, &code).await.unwrap()["phase"],
            "cancelled"
        );
        let active:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.room_members m JOIN mafia.rooms r ON r.id=m.room_id WHERE r.code=$1 AND m.active").bind(&code).fetch_one(&pool).await.unwrap();
        assert_eq!(active, 0);
    }
}
