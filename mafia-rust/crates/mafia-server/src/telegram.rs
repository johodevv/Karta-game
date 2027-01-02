//! Dedicated Telegram transport; protected bot identities are rejected at startup.
use crate::{payments, store};
use mafia_core::catalog::{Catalog, MAIN_MENU};
use reqwest::Client;
use serde_json::{Value, json};
use sqlx::{Connection, PgPool};
use std::{sync::Arc, time::Duration};

#[derive(Debug, thiserror::Error)]
pub enum BotError {
    #[error("Telegram request failed (credentials are redacted)")]
    Network,
    #[error("Telegram rejected the request")]
    Telegram { code: i64, retry_after: i64 },
    #[error("Telegram bot identity or webhook guard failed")]
    Identity,
    #[error("database operation failed (credentials are redacted)")]
    Database,
    #[error("another Mafia bot worker is already running")]
    AlreadyRunning,
}

pub struct Telegram {
    client: Client,
    token: String,
}

impl Telegram {
    pub fn id(&self) -> Option<i64> {
        self.token.split(':').next()?.parse().ok()
    }
    pub fn new(token: String) -> Result<Self, BotError> {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(40))
            .build()
            .map_err(|_| BotError::Network)?;
        Ok(Self { client, token })
    }

    pub async fn call(&self, method: &str, payload: Value) -> Result<Value, BotError> {
        // Never emit a reqwest error: its URL contains the token.
        let response = self
            .client
            .post(format!(
                "https://api.telegram.org/bot{}/{method}",
                self.token
            ))
            .json(&payload)
            .send()
            .await
            .map_err(|_| BotError::Network)?;
        let value: Value = response.json().await.map_err(|_| BotError::Network)?;
        if value["ok"] != true {
            return Err(BotError::Telegram {
                code: value["error_code"].as_i64().unwrap_or(0),
                retry_after: value["parameters"]["retry_after"].as_i64().unwrap_or(10),
            });
        }
        Ok(value["result"].clone())
    }

    pub async fn guard(&self, expected_id: i64) -> Result<(), BotError> {
        // Neither the reference bot nor KartaXona can be used by this prototype.
        if expected_id <= 0 || [8823453910, 9242607694].contains(&expected_id) {
            return Err(BotError::Identity);
        }
        let me = self.call("getMe", json!({})).await?;
        if me["id"].as_i64() != Some(expected_id) {
            return Err(BotError::Identity);
        }
        let webhook = self.call("getWebhookInfo", json!({})).await?;
        if webhook["url"].as_str() != Some("") {
            return Err(BotError::Identity);
        }
        Ok(())
    }
}

pub fn keyboard() -> Value {
    json!({"inline_keyboard":MAIN_MENU.iter().map(|row| row.iter().map(|&(text, code)| json!({"text":text,"callback_data":format!("menu:{code}")})).collect::<Vec<_>>()).collect::<Vec<_>>()})
}
pub fn role_keyboard(catalog: &Catalog) -> Value {
    let mut roles = Vec::with_capacity(catalog.roles.len());
    for code in ["mafia", "commissioner"] {
        if let Some(role) = catalog.role(code) {
            roles.push(role);
        }
    }
    roles.extend(
        catalog
            .roles
            .iter()
            .filter(|r| !["mafia", "commissioner"].contains(&r.code.as_str())),
    );
    let mut rows = roles
        .chunks(2)
        .map(|row| {
            row.iter().map(|role| {
        json!({"text":role.name,"callback_data":format!("menu:role_{}",role.code)})
    }).collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    rows.push(vec![
        json!({"text":"⬅️ Menyuga qaytish","callback_data":"menu:start"}),
    ]);
    json!({"inline_keyboard":rows})
}

fn response_keyboard(code: &str, catalog: &Catalog, menu: &Value) -> Value {
    if code == "roles" {
        role_keyboard(catalog)
    } else if code.starts_with("role_") {
        json!({"inline_keyboard":[[{"text":"🎭 Rollarga qaytish","callback_data":"menu:roles"}],[{"text":"⬅️ Menyuga qaytish","callback_data":"menu:start"}]]})
    } else {
        menu.clone()
    }
}
fn localized_response_keyboard(
    code: &str,
    catalog: &Catalog,
    menu: &Value,
    language: &str,
) -> Value {
    let mut keyboard = if code == "language"
        || code
            .strip_prefix("lang_")
            .is_some_and(crate::i18n::supported)
    {
        json!({"inline_keyboard":[[{"text":"O‘zbekcha","callback_data":"menu:lang_uz"},{"text":"Русский","callback_data":"menu:lang_ru"},{"text":"English","callback_data":"menu:lang_en"}],[{"text":"⬅️ Menyuga qaytish","callback_data":"menu:start"}]]})
    } else {
        response_keyboard(code, catalog, menu)
    };
    if let Some(rows) = keyboard["inline_keyboard"].as_array_mut() {
        for row in rows {
            if let Some(buttons) = row.as_array_mut() {
                for button in buttons {
                    let label = if let Some(role) = button["callback_data"]
                        .as_str()
                        .and_then(|value| value.strip_prefix("menu:role_"))
                    {
                        crate::i18n::role_name(language, catalog, role)
                    } else {
                        crate::i18n::text(language, button["text"].as_str().unwrap_or(""))
                    };
                    button["text"] = json!(label);
                }
            }
        }
    }
    keyboard
}
pub fn mini_app_url(raw: &str) -> Option<String> {
    let url = reqwest::Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    Some(url.to_string())
}
pub fn keyboard_with_links(url: Option<&str>, username: &str) -> Value {
    let mut k = keyboard();
    if let Some(url) = url.and_then(mini_app_url) {
        k["inline_keyboard"][0][0] = json!({"text":MAIN_MENU[0][0].0,"web_app":{"url":url}});
    }
    if valid_username(username) {
        k["inline_keyboard"][4][0] = json!({"text":MAIN_MENU[4][0].0,"url":format!("https://t.me/{username}?startgroup=true")});
    }
    k
}
fn valid_username(s: &str) -> bool {
    (5..=32).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
async fn private_text(
    pool: &PgPool,
    catalog: &Catalog,
    sender: &Value,
    command: &str,
    text: &str,
    key: &str,
) -> Result<String, BotError> {
    let owner = sender["id"].as_i64().ok_or(BotError::Identity)?;
    let mut language = crate::i18n::language(pool, owner)
        .await
        .map_err(|_| BotError::Database)?;
    if matches!(command, "paysupport" | "support") {
        let support = std::env::var("MAFIA_SUPPORT_USERNAME").unwrap_or_default();
        return Ok(if valid_username(&support) {
            crate::i18n::format(
                &language,
                "To‘lov bo‘yicha yordam: @{support}\nBuyurtma raqami va Telegram IDingizni yuboring. Bot tokeni yoki parolingizni yubormang.",
                &[("support", support.as_str())],
            )
        } else {
            crate::i18n::text(
                &language,
                "To‘lovlar hali ochilmagan. Qo‘llab-quvvatlash manzili sozlanmoqda.",
            )
        });
    }
    if command == "help" {
        return Ok(crate::i18n::text(
            &language,
            &text_for(command, catalog, ""),
        ));
    }

    let active: Option<bool> =
        sqlx::query_scalar("SELECT active FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_optional(pool)
            .await
            .map_err(|_| BotError::Database)?;
    if active == Some(false) {
        return Ok(crate::i18n::text(
            &language,
            "Hisobingiz cheklangan. Administrator bilan bog‘laning.",
        ));
    }
    if active.is_none() {
        let identity: crate::auth::TelegramIdentity =
            serde_json::from_value(sender.clone()).map_err(|_| BotError::Identity)?;
        let referrer = if command == "start" {
            text.split_whitespace()
                .nth(1)
                .and_then(|s| s.strip_prefix("ref_"))
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|id| *id > 0 && *id != owner)
        } else {
            None
        };
        crate::auth::login(pool, &identity, referrer)
            .await
            .map_err(|_| BotError::Database)?;
        language = crate::i18n::language(pool, owner)
            .await
            .map_err(|_| BotError::Database)?;
    }
    let name = sender["first_name"].as_str().unwrap_or("O‘yinchi");
    if let Some(selected) = command
        .strip_prefix("lang_")
        .filter(|value| crate::i18n::supported(value))
    {
        crate::profiles::patch(
            pool,
            owner,
            crate::profiles::ProfilePatch {
                display_name: None,
                language_code: Some(selected.into()),
                couple_opt_in: None,
            },
        )
        .await
        .map_err(|_| BotError::Database)?;
        return Ok(crate::i18n::text(selected, "Til saqlandi"));
    }

    if command == "bonus" {
        return match crate::economy::mutate(
            pool,
            catalog,
            owner,
            key,
            crate::economy::Mutation::DailyBonus,
        )
        .await
        {
            Ok(_) => Ok(crate::i18n::text(
                &language,
                "Kunlik bonus hisobingizga qo‘shildi: +120 SC.",
            )),
            Err(crate::economy::EconomyError::Database) => Err(BotError::Database),
            Err(e) => Ok(crate::i18n::text(&language, &e.to_string())),
        };
    }
    if command == "start" {
        sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=true WHERE telegram_id=$1")
            .bind(owner)
            .execute(pool)
            .await
            .map_err(|_| BotError::Database)?;
    }
    let p = crate::profiles::profile(pool, owner)
        .await
        .map_err(|_| BotError::Database)?;
    let username = std::env::var("MAFIA_BOT_USERNAME").unwrap_or_default();
    if let Some(code) = command.strip_prefix("role_") {
        return Ok(catalog
            .role(code)
            .map(|role| {
                format!(
                    "🎭 {}\n{}",
                    crate::i18n::role_name(&language, catalog, code),
                    crate::i18n::role_text(&language, role)
                )
            })
            .unwrap_or_else(|| crate::i18n::text(&language, "Rol topilmadi.")));
    }
    if command == "roles" {
        use mafia_core::catalog::Category;
        let sections = [
            (Category::Civilian, "👥 Aholi tomoni"),
            (Category::Mafia, "🕵 Mafia tomoni"),
            (Category::Neutral, "🎭 Yakka / Neytral"),
        ]
        .iter()
        .map(|(category, label)| {
            format!(
                "{}\n{}",
                crate::i18n::text(&language, label),
                catalog
                    .roles
                    .iter()
                    .filter(|role| role.telegram_category == *category)
                    .map(|role| crate::i18n::role_name(&language, catalog, &role.code))
                    .collect::<Vec<_>>()
                    .join(" · ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
        return Ok(crate::i18n::format(
            &language,
            "🎭 Rollar — {count} ta\n\n{sections}\n\nBatafsil tanishish uchun pastdagi rol tugmasini bosing.",
            &[
                ("count", &catalog.roles.len().to_string()),
                ("sections", &sections),
            ],
        ));
    }
    let answer=match command {
        "start"|"profile"|"cabinet"=>crate::i18n::format(&language,"🎭 {name}\nID {id}\n\n🪙 {sc} SC · 💎 {diamond}\n🎲 O‘yinlar {games} · 🏆 G‘alabalar {wins}\n👑 VIP {vip}\n\nShaxsiy kabinetdan o‘yinlar, do‘kon, liga va juftliklarni oching.",&[("name",p["display_name"].as_str().unwrap_or(name)),("id",&owner.to_string()),("sc",&p["balances"]["sc"].to_string()),("diamond",&p["balances"]["diamond"].to_string()),("games",&p["games_played"].to_string()),("wins",&p["games_won"].to_string()),("vip",&crate::i18n::text(&language,if p["vip"]["active"]==true{"faol"}else{"faol emas"}))]),
        "shop"=>{
            let mut tx=pool.begin().await.map_err(|_|BotError::Database)?;let mut rows=Vec::new();
            for item in mafia_core::shop::PRODUCTS{match crate::economy::product_quote(&mut tx,item.code).await{Ok((currency,price))=>rows.push(format!("• {} — {} {}",crate::i18n::text(&language,item.name),price,crate::i18n::text(&language,if currency==mafia_core::shop::Currency::Sc{"SC"}else{"olmos"}))),Err(crate::economy::EconomyError::Invalid)=>{},Err(_)=>return Err(BotError::Database)}}
            crate::i18n::format(&language,"🛒 Do‘kon\n🪙 {sc} · 💎 {diamond}\n\n{items}\n\nXaridni shaxsiy kabinetda narxini tasdiqlab bajaring.",&[("sc",&p["balances"]["sc"].to_string()),("diamond",&p["balances"]["diamond"].to_string()),("items",&rows.join("\n"))])
        },
        "achievements"=>{let unlocked=p["unlocked_achievements"].as_array().cloned().unwrap_or_default();let rows=mafia_core::shop::ACHIEVEMENTS.iter().map(|a|format!("{} {} — {}",if unlocked.iter().any(|v|v==a.code){"🏅"}else{"🔒"},crate::i18n::text(&language,a.name),crate::i18n::text(&language,a.description))).collect::<Vec<_>>();crate::i18n::format(&language,"Yutuqlar {count}/13\n{items}",&[("count",&unlocked.len().to_string()),("items",&rows.join("\n"))])},
        "invite"=>if valid_username(&username){crate::i18n::format(&language,"Do‘st taklif qilish: {link}\nFaollik va liga sovrinlarini shaxsiy kabinetda kuzating.",&[("link",&format!("https://t.me/{username}?start=ref_{owner}"))])}else{"Bot havolasi hali sozlanmagan.".into()},
        "transfer"=>"Sales Coin, olmos va sovg‘alarni shaxsiy kabinet → Do‘kon → Sovg‘a va o‘tkazmalar bo‘limida yuboring. Tasdiqlashdan oldin oluvchining IDsi va summani tekshiring.".into(),
        "rename"=>"Ismni o‘zgartirish: Shaxsiy kabinet → Profil → ism yonidagi ✎ tugmasi.".into(),
        "language"=>crate::i18n::text(&language,"Tilni tanlang:"),
        "bunker"=>"Bunker: kamida 4 ishtirokchi. Har kuni bitta yashirin karta ochiladi; keyin muhokama va yashirin ovoz. Kerakli mutaxassisni, kamida bir erkak va bir ayolni saqlang. Jonli xonani shaxsiy kabinetdan oching. Katalog hali qisman tekshirilgan.".into(),
        "league"|"liga"=>"Shaxsiy kabinet → Shahar ligasi: mavsum, oilalar, haftalik TOP, do‘stlar marafoni va bezaklar.".into(),
        "juftlik"|"couples"=>{let c=crate::couples::view(pool,owner).await.map_err(|_|BotError::Database)?;if c["partner"].is_object(){crate::i18n::format(&language,"♥ Sizning juftingiz: {name}\nJuftlikni shaxsiy kabinetdan boshqaring.",&[("name",c["partner"]["name"].as_str().unwrap_or(""))])}else{"Juftliklar dunyosini shaxsiy kabinetdan oching. Qidiruv ixtiyoriy; juftlik taklifni ikkinchi tomon qabul qilgach tuziladi.".into()}},
        "admin"|"owner"=>"Boshqaruv huquqi berilgan hisobda shaxsiy kabinet profilining pastida Admin / Ega paneli ko‘rinadi. Huquqlar har so‘rovda serverda tekshiriladi.".into(),
        _=>text_for(command,catalog,name)
    };
    Ok(crate::i18n::text(&language, &answer))
}

fn text_for(code: &str, catalog: &Catalog, name: &str) -> String {
    match code {
        "start" => format!("Salom, {name}!\nShaxsiy kabinetdan Mafia, Bunker, do‘kon va liga bo‘limlarini oching."),
        "roles" => {
            use mafia_core::catalog::Category;
            let sections = [(Category::Civilian,"👥 Aholi tomoni"),(Category::Mafia,"🕵 Mafia tomoni"),(Category::Neutral,"🎭 Yakka / Neytral")];
            let rows=sections.iter().map(|(category,label)|format!("{label}\n{}",catalog.roles.iter().filter(|r|r.telegram_category==*category).map(|r|r.name.as_str()).collect::<Vec<_>>().join(" · "))).collect::<Vec<_>>().join("\n\n");
            format!("🎭 Rollar — 34 ta\n\n{rows}\n\nBatafsil tanishish uchun pastdagi rol tugmasini bosing.")
        }
        "help" => "📘 Qo‘llanma\nShaxsiy kabinet → Jonli → Mafia yoki Bunker → xona yaratish yoki kod bilan kirish.\nMafia: tun → muhokama → ovoz. Rol va tanlov faqat o‘zingizga ko‘rinadi.\nBunker: karta ochish → muhokama → yashirin ovoz.\n/bonus — kunlik bonus; /liga — liga; /juftlik — juftlik; /paysupport — to‘lov yordami.\nGuruhda botni admin qiling: /group → /game → ishtirokchilar qo‘shilgach /start_game. Bunker: /start_bunker → /goo_bunker. /players — ishtirokchilar; /myrole — shaxsiy rol; /leave — chiqish. /stop_game va /stop_bunker — admin bekor qilishi.".into(),
        "paysupport" | "support" => {
            let support=std::env::var("MAFIA_SUPPORT_USERNAME").unwrap_or_default();
            if (5..=32).contains(&support.len())&&support.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_') {
                format!("To‘lov bo‘yicha yordam: @{support}\nBuyurtma raqami va Telegram IDingizni yuboring. Bot tokeni yoki parolingizni yubormang.")
            } else {"To‘lovlar hali ochilmagan. Qo‘llab-quvvatlash manzili sozlanmoqda.".into()}
        }
        role if role.starts_with("role_") => {
            catalog.role(&role[5..]).map_or_else(|| "Rol topilmadi.".into(), |r| format!("🎭 {}\n{}",r.name,if r.card_text.is_empty(){&r.observed_summary}else{&r.card_text}))
        }
        _ => "Bu bo‘lim hali Rust’da tayyorlanmoqda. Hozir haqiqiy xarid yoki o‘yin bajarilmaydi.".into(),
    }
}

pub async fn run(
    bot: Telegram,
    bot_id: i64,
    pool: PgPool,
    catalog: Arc<Catalog>,
) -> Result<(), BotError> {
    // Dedicated connection stays open for the lifetime of the poller. A health request
    // verifies that its session lock still exists before the next Telegram update pull.
    let mut lock_connection = pool.acquire().await.map_err(|_| BotError::Database)?;
    let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
        .bind(bot_id)
        .fetch_one(&mut *lock_connection)
        .await
        .map_err(|_| BotError::Database)?;
    if !acquired {
        return Err(BotError::AlreadyRunning);
    }
    bot.guard(bot_id).await?;
    let app_url = mini_app_url(&std::env::var("MAFIA_MINI_APP_URL").unwrap_or_default());
    let menu = keyboard_with_links(
        app_url.as_deref(),
        &std::env::var("MAFIA_BOT_USERNAME").unwrap_or_default(),
    );
    loop {
        lock_connection
            .ping()
            .await
            .map_err(|_| BotError::Database)?;
        let offset = store::next_offset(&pool, bot_id)
            .await
            .map_err(|_| BotError::Database)?;
        match bot.call("getUpdates", json!({"offset":offset,"timeout":2,"limit":20,"allowed_updates":["message","callback_query","pre_checkout_query"]})).await {
            Ok(updates) => {
                if let Some(updates) = updates.as_array() {
                    for update in updates {
                        let Some(update_id) = update["update_id"].as_i64() else { continue };
                        if let Some(query)=update.get("pre_checkout_query").filter(|v|v.is_object()) {
                            let allowed=payments::checkout(&pool,query["from"]["id"].as_i64().unwrap_or(0),query["invoice_payload"].as_str().unwrap_or(""),query["currency"].as_str().unwrap_or(""),query["total_amount"].as_i64().unwrap_or(0)).await.map_err(|_|BotError::Database)?;
                            let mut response=json!({"pre_checkout_query_id":query["id"],"ok":allowed});
                            if !allowed {response["error_message"]=json!("Buyurtma eskirgan yoki mos emas. Do‘kondan qayta oching.");}
                            bot.call("answerPreCheckoutQuery",response).await?;
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_|BotError::Database)?;
                            continue;
                        }
                        let callback = &update["callback_query"];
                        let message = if callback.is_object() { &callback["message"] } else { &update["message"] };
                        let sender = if callback.is_object() { &callback["from"] } else { &message["from"] };
                        let chat_id = message["chat"]["id"].as_i64();
                        let user_id = sender["id"].as_i64().filter(|id| *id>0);
                        let (Some(chat_id),Some(user_id)) = (chat_id,user_id) else {
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_| BotError::Database)?;
                            continue
                        };
                        if sender["is_bot"] == true {
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_| BotError::Database)?;
                            continue
                        }
                        if let Some(receipt)=message.get("refunded_payment").filter(|v|v.is_object()) {
                            let result=match serde_json::from_value::<payments::Receipt>(receipt.clone()) {Ok(r)=>crate::refunds::confirm(&pool,user_id,&r).await,Err(_)=>Err(payments::Error::Invalid)};
                            match result {Ok(_)=>{},Err(payments::Error::Database)=>return Err(BotError::Database),Err(_)=>payments::record_rejection(&pool,user_id,receipt).await.map_err(|_|BotError::Database)?};
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_|BotError::Database)?;continue;
                        }
                        if let Some(receipt)=message.get("successful_payment").filter(|v|v.is_object()) {
                            let result=match serde_json::from_value::<payments::Receipt>(receipt.clone()) {
                                Ok(receipt)=>payments::fulfill(&pool,user_id,&receipt).await,
                                Err(_)=>Err(payments::Error::Invalid),
                            };
                            let answer=match result {
                                Ok(_)=>"To‘lov tasdiqlandi. Xaridingiz hisobingizga qo‘shildi.",
                                Err(payments::Error::Database)=>return Err(BotError::Database),
                                Err(_)=>{payments::record_rejection(&pool,user_id,receipt).await.map_err(|_|BotError::Database)?;"To‘lov qo‘lda tekshirish uchun saqlandi. Qo‘llab-quvvatlash bilan bog‘laning."}
                            };
                            store::enqueue(&pool,bot_id,update_id,chat_id,None,json!({"chat_id":chat_id,"text":answer})).await.map_err(|_|BotError::Database)?;
                            continue;
                        }
                        if let Some(id) = callback["id"].as_str() { let _ = bot.call("answerCallbackQuery", json!({"callback_query_id":id})).await; }
                        match crate::telegram_games::handle(&bot,&pool,update,std::env::var("MAFIA_ROOMS_ENABLED").as_deref()==Ok("true")).await {
                            Ok(true)=>continue,
                            Ok(false)=>{},
                            Err(crate::rooms::Error::Database|crate::rooms::Error::Economy(crate::economy::EconomyError::Database))=>return Err(BotError::Database),
                            Err(e)=>{store::enqueue(&pool,bot_id,update_id,user_id,None,json!({"chat_id":user_id,"text":e.to_string()})).await.map_err(|_|BotError::Database)?;continue;}
                        }
                        let name = sender["first_name"].as_str().unwrap_or("O‘yinchi").chars().take(32).collect::<String>();
                        let text = message["text"].as_str().unwrap_or("");
                        let command = text.split_whitespace().next().unwrap_or("").split('@').next().unwrap_or("").trim_start_matches('/');
                        let code = callback["data"].as_str().and_then(|data| data.strip_prefix("menu:")).unwrap_or(command);
                        let private = message["chat"]["type"] == "private";
                        // Never answer every ordinary group message or service update.
                        if !private && (!text.starts_with('/') || callback.is_object()) {
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_|BotError::Database)?;continue;
                        }
                        if private {
                            let known:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.profiles WHERE telegram_id=$1)").bind(user_id).fetch_one(&pool).await.map_err(|_|BotError::Database)?;
                            if !known {let identity:crate::auth::TelegramIdentity=serde_json::from_value(sender.clone()).map_err(|_|BotError::Identity)?;let referrer=if code=="start"{text.split_whitespace().nth(1).and_then(|s|s.strip_prefix("ref_")).and_then(|s|s.parse::<i64>().ok()).filter(|id|*id>0&&*id!=user_id)}else{None};crate::auth::login(&pool,&identity,referrer).await.map_err(|_|BotError::Database)?;}
                            if code=="stop" {sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=false WHERE telegram_id=$1").bind(user_id).execute(&pool).await.map_err(|_|BotError::Database)?;store::enqueue(&pool,bot_id,update_id,user_id,None,json!({"chat_id":user_id,"text":"Xabar tarqatishdan chiqdingiz. Qayta yoqish: /start"})).await.map_err(|_|BotError::Database)?;continue;}
                            if code=="start"{sqlx::query("UPDATE mafia.profiles SET bot_chat_allowed=true WHERE telegram_id=$1").bind(user_id).execute(&pool).await.map_err(|_|BotError::Database)?;}
                            if !["paysupport","support","help","language","lang_uz","lang_ru","lang_en"].contains(&code) {
                                match crate::subscriptions::missing(&pool,Some(&bot),user_id).await {
                                    Ok(channels) if !channels.is_empty()=>{store::enqueue(&pool,bot_id,update_id,user_id,None,json!({"chat_id":user_id,"text":crate::subscriptions::explanation(&channels)})).await.map_err(|_|BotError::Database)?;continue;},
                                    Err(_)=>{store::enqueue(&pool,bot_id,update_id,user_id,None,json!({"chat_id":user_id,"text":"Obunani tekshirish vaqtincha bajarilmadi. Qayta urinib ko‘ring."})).await.map_err(|_|BotError::Database)?;continue;},
                                    _=>{}
                                }
                            }
                        }
                        let answer = if private {
                            private_text(&pool,&catalog,sender,code,text,&format!("telegram:{bot_id}:{update_id}")).await?
                        } else if code == "group" {
                            match crate::groups::sync(&bot,&pool,chat_id,message["chat"]["title"].as_str().unwrap_or("Guruh"),user_id).await {
                                Ok(())=>"Guruh va adminlar ro‘yxati yangilandi. Shaxsiy kabinet → Guruhlar bo‘limidan sozlang.".into(),
                                Err(_)=>"Guruhni ulash uchun siz guruh admini bo‘lishingiz, bot esa adminlarni tekshira olishi kerak. Botga admin huquqini berib /group ni qayta yuboring.".into()
                            }
                        } else if ["game","start_game","start_bunker","start","help"].contains(&code) {
                            "Guruh o‘yinlari bu serverda vaqtincha o‘chirilgan. Administrator MAFIA_ROOMS_ENABLED sozlamasini tekshirsin. Guruhni kabinetga ulash: /group".into()
                        } else {
                            store::acknowledge(&pool,bot_id,update_id).await.map_err(|_|BotError::Database)?;continue;
                        };
                        let mut payload = json!({"chat_id":chat_id,"text":answer});
                        if private {let language=crate::i18n::language(&pool,user_id).await.map_err(|_|BotError::Database)?;payload["reply_markup"]=localized_response_keyboard(code,&catalog,&menu,&language);}
                        store::enqueue(&pool,bot_id,update_id,chat_id,Some((user_id,&name)),payload).await.map_err(|_| BotError::Database)?;
                    }
                }
            }
            Err(BotError::Telegram { code: 409, .. }) => return Err(BotError::AlreadyRunning),
            Err(error) => { tracing::warn!(error=%error,"Telegram polling paused"); tokio::time::sleep(Duration::from_secs(5)).await; }
        }
        crate::broadcast::tick(&pool, bot_id)
            .await
            .map_err(|_| BotError::Database)?;
        crate::refunds::tick(
            &pool,
            &bot,
            std::env::var("MAFIA_PAYMENTS_ENABLED").as_deref() == Ok("true"),
        )
        .await
        .map_err(|_| BotError::Database)?;
        crate::delivery::drain(&bot, &pool, bot_id)
            .await
            .map_err(|_| BotError::Database)?;
        if crate::delivery::cooling_down(&pool, bot_id)
            .await
            .map_err(|_| BotError::Database)?
        {
            continue;
        }
        for pending in store::pending(&pool, bot_id)
            .await
            .map_err(|_| BotError::Database)?
        {
            match bot.call("sendMessage", pending.payload).await {
                Ok(_) => store::delivered(&pool, pending.id)
                    .await
                    .map_err(|_| BotError::Database)?,
                Err(BotError::Telegram { code, retry_after }) => {
                    store::retry(&pool, pending.id, retry_after, matches!(code, 400 | 403))
                        .await
                        .map_err(|_| BotError::Database)?;
                    if code == 429 {
                        crate::delivery::pause(&pool, bot_id, retry_after)
                            .await
                            .map_err(|_| BotError::Database)?;
                        break;
                    }
                }
                Err(_) => {
                    store::retry(&pool, pending.id, 10, false)
                        .await
                        .map_err(|_| BotError::Database)?;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mini_app_buttons_accept_only_configured_https_without_credentials() {
        for url in [
            "http://example.com",
            "javascript:alert(1)",
            "https://user:password@example.com",
            "",
        ] {
            assert!(mini_app_url(url).is_none());
        }
        let k = keyboard_with_links(Some("https://mafia.example/game"), "NewMafiaBot");
        assert_eq!(
            k["inline_keyboard"][0][0]["web_app"]["url"],
            "https://mafia.example/game"
        );
        assert!(k["inline_keyboard"][0][0].get("callback_data").is_none());
        assert_eq!(
            k["inline_keyboard"][4][0]["url"],
            "https://t.me/NewMafiaBot?startgroup=true"
        );
        assert_eq!(k["inline_keyboard"][5][0]["callback_data"], "menu:roles");
        let c = Catalog::load().unwrap();
        let roles = role_keyboard(&c);
        let rows = roles["inline_keyboard"].as_array().unwrap();
        assert_eq!(rows.len(), 18);
        assert_eq!(rows[0][0]["callback_data"], "menu:role_mafia");
        assert_eq!(rows[0][1]["callback_data"], "menu:role_commissioner");
        let callbacks = rows[..17]
            .iter()
            .flat_map(|row| row.as_array().unwrap())
            .map(|button| button["callback_data"].as_str().unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(callbacks.len(), 34);
        for role in &c.roles {
            assert!(callbacks.contains(format!("menu:role_{}", role.code).as_str()));
        }
        assert_eq!(
            response_keyboard("role_commissioner", &c, &k)["inline_keyboard"][0][0]["callback_data"],
            "menu:roles"
        );
    }
    #[test]
    fn exact_menu_row_layout_and_reference_role_card_are_preserved() {
        let c = Catalog::load().unwrap();
        let k = keyboard();
        assert_eq!(k["inline_keyboard"].as_array().unwrap().len(), 8);
        assert_eq!(k["inline_keyboard"][2].as_array().unwrap().len(), 2);
        assert_eq!(k["inline_keyboard"][5][0]["callback_data"], "menu:roles");
        assert!(
            text_for("role_werewolf", &c, "Ali").contains(&c.role("werewolf").unwrap().card_text)
        );
        assert!(text_for("shop", &c, "Ali").contains("tayyorlanmoqda"));
        assert_eq!(text_for("role_invented", &c, "Ali"), "Rol topilmadi.");
    }

    #[tokio::test]
    async fn existing_production_and_reference_bots_are_rejected_before_any_network_call() {
        let bot = Telegram::new("local-test-only".into()).unwrap();
        for id in [0, -1, 8823453910, 9242607694] {
            assert!(matches!(bot.guard(id).await, Err(BotError::Identity)));
        }
    }
    #[tokio::test]
    async fn saved_languages_localize_private_replies_and_preserve_callbacks_and_names() {
        let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
            eprintln!("SKIPPED owned locale PostgreSQL");
            return;
        };
        assert_eq!(
            url,
            "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231"
        );
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(3)
            .connect(&url)
            .await
            .unwrap();
        crate::store::migrate(&pool).await.unwrap();
        let owner = 16_000_000_000_000 + (crate::auth::unix_now() % 1_000_000_000) * 10;
        let sender =
            json!({"id":owner,"first_name":"Profil {id}","is_bot":false,"language_code":"uz"});
        let identity = serde_json::from_value(sender.clone()).unwrap();
        crate::auth::login(&pool, &identity, None).await.unwrap();
        let catalog = Catalog::load().unwrap();
        let selected = private_text(&pool, &catalog, &sender, "lang_ru", "", "locale-fixture-ru")
            .await
            .unwrap();
        assert_eq!(selected, "Язык сохранён");
        assert_eq!(crate::i18n::language(&pool, owner).await.unwrap(), "ru");
        let profile = private_text(
            &pool,
            &catalog,
            &sender,
            "profile",
            "",
            "locale-fixture-profile",
        )
        .await
        .unwrap();
        assert!(profile.contains("Profil {id}"));
        assert!(profile.contains("Игр: 0"));
        let role = private_text(
            &pool,
            &catalog,
            &sender,
            "role_commissioner",
            "",
            "locale-fixture-role",
        )
        .await
        .unwrap();
        assert!(role.contains("Комиссар"));
        assert!(!role.contains("Har tunda"));
        let original = keyboard_with_links(Some("https://example.com/mafia"), "fixture_bot");
        let translated = localized_response_keyboard("profile", &catalog, &original, "ru");
        assert_eq!(
            translated["inline_keyboard"][0][0]["web_app"],
            original["inline_keyboard"][0][0]["web_app"]
        );
        assert_eq!(
            translated["inline_keyboard"][1][0]["callback_data"],
            original["inline_keyboard"][1][0]["callback_data"]
        );
        assert_eq!(
            translated["inline_keyboard"][0][0]["text"],
            "🌐 Личный кабинет"
        );
        let roles = localized_response_keyboard("roles", &catalog, &original, "ru");
        let buttons = roles["inline_keyboard"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row.as_array().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            buttons
                .iter()
                .filter(|b| b["callback_data"]
                    .as_str()
                    .is_some_and(|value| value.starts_with("menu:role_")))
                .count(),
            34
        );
        let commissioner = buttons
            .iter()
            .find(|b| b["callback_data"] == "menu:role_commissioner")
            .unwrap();
        assert_eq!(commissioner["text"], "Комиссар");
        let languages = localized_response_keyboard("language", &catalog, &original, "ru");
        assert_eq!(languages["inline_keyboard"][0].as_array().unwrap().len(), 3);
        private_text(&pool, &catalog, &sender, "lang_en", "", "locale-fixture-en")
            .await
            .unwrap();
        let english = private_text(
            &pool,
            &catalog,
            &sender,
            "profile",
            "",
            "locale-fixture-en-profile",
        )
        .await
        .unwrap();
        assert!(english.contains("Games: 0"));
        assert!(english.contains("Profil {id}"));
        sqlx::query("UPDATE mafia.profiles SET active=false WHERE telegram_id=$1")
            .bind(owner)
            .execute(&pool)
            .await
            .unwrap();
        let support = private_text(
            &pool,
            &catalog,
            &sender,
            "paysupport",
            "",
            "locale-fixture-support",
        )
        .await
        .unwrap();
        assert!(support.starts_with("Payment"));
    }
}
