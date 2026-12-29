//! Do'stlar bilan bog'liq xabarlar: havola bilan kirish, taklif mukofoti, do'stni stolga
//! chaqirish va o'yindan keyingi hisob. O'yinchi ilovada bo'lsa xabar WebSocket orqali,
//! bo'lmasa (faqat o'ziga tegishli hodisada) botdan shaxsiy xabar bo'lib boradi.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::auth::PlayerInfo;
use crate::bank::{unix_secs, Bank};
use crate::battle::Battles;
use crate::crier::Crier;
use crate::friends::{
    gold_dots, Person, RefPaid, RefProgress, Start, GOLD_DAILY, GOLD_DAYS, REF_FIRST, REF_GOAL, REF_REWARD, REF_STEPS,
};
use crate::grouptable::GroupTables;
use crate::hub::Hub;
use crate::inviter::Inviter;
use crate::protocol::{ApiError, ErrorCode, GameKind, ServerMsg, Stage, TableMode, TableSummary};
use crate::telegram::{plain_name, thousands, Lang, Telegram};
use crate::writer::Writer;

/// Bitta do'stni qayta chaqirish oralig'i: ilovadagi va bot xabari bilan.
const CALL_GAP_ONLINE: Duration = Duration::from_secs(20);
const CALL_GAP_CHAT: Duration = Duration::from_secs(3 * 60);
/// Bitta odamga chaqiruv xabari (kim chaqirsa ham) shundan tez-tez yuborilmaydi.
const CALLED_GAP: Duration = Duration::from_secs(60);
/// Do'st bo'lmagan odam: bitta odam uni qayta chaqirishi va undan qat'i nazar umumiy oraliq.
const CALL_GAP_STRANGER: Duration = Duration::from_secs(60);
const NUDGE_GAP: Duration = Duration::from_secs(20);
/// «Do'stingiz kirdi» bot xabari shundan tez-tez yuborilmaydi.
const JOINED_GAP: Duration = Duration::from_secs(3_600);

/// Tugagan o'yin.
#[derive(Clone, Debug)]
pub struct Finished {
    pub code: String,
    /// Stoldagi odamlar va yutganmi.
    pub outcome: Vec<(i64, bool)>,
    /// Yutqazganlar orasida AI bor.
    pub ai_lost: bool,
    /// O'yinni oxirigacha o'zi o'ynaganlar.
    pub played: Vec<i64>,
    /// Yopiq stol: birga o'ynaganlar do'stlar ro'yxatiga qo'shiladi.
    pub private: bool,
}

pub struct Social {
    bank: Bank,
    pub hub: Arc<Hub>,
    telegram: Option<Arc<Telegram>>,
    calls: Mutex<HashMap<(i64, i64), Instant>>,
    called: Mutex<HashMap<i64, Instant>>,
    nudged: Mutex<HashMap<i64, Instant>>,
    joined: Mutex<HashMap<i64, Instant>>,
    pub battles: Arc<Battles>,
    /// AI raqibning takliflari va xabarlari.
    pub inviter: Inviter,
    /// Odam ochgan stollarni guruhga va ilovadagilarga aytadi.
    pub crier: Crier,
    /// Begona guruhlarda `/oyna` bilan ochilgan stollar.
    pub group_tables: Arc<GroupTables>,
}

/// Bot xabaridagi ism (havolasiz); bo'sh chiqsa «do'stingiz».
fn friend_name(name: &str, lang: Lang) -> String {
    let name = plain_name(name, 32);
    if !name.is_empty() {
        return name;
    }
    match lang {
        Lang::Uz => "Do‘stingiz",
        Lang::Ru => "Ваш друг",
        Lang::En => "Your friend",
    }
    .into()
}

/// Vaqt oralig'ini tekshirish va belgilash. Eskirgan yozuvlar o'chiriladi.
fn pass<K: std::hash::Hash + Eq + Copy>(map: &Mutex<HashMap<K, Instant>>, key: K, gap: Duration) -> bool {
    let mut m = map.lock().expect("qulf");
    if m.len() > 5_000 {
        m.retain(|_, t| t.elapsed() < gap);
    }
    if m.get(&key).is_some_and(|t| t.elapsed() < gap) {
        return false;
    }
    m.insert(key, Instant::now());
    true
}

impl Social {
    pub fn new(bank: Bank, hub: Arc<Hub>, telegram: Option<Arc<Telegram>>, writer: Arc<Writer>) -> Arc<Social> {
        let battles = Battles::new(bank.clone(), Arc::clone(&hub), telegram.clone());
        Arc::new(Social {
            inviter: Inviter::new(bank.clone(), Arc::clone(&hub), telegram.clone(), writer),
            crier: Crier::new(bank.clone(), telegram.clone()),
            group_tables: Arc::new(GroupTables::new(bank.clone(), telegram.clone())),
            battles,
            bank,
            hub,
            telegram,
            calls: Mutex::default(),
            called: Mutex::default(),
            nudged: Mutex::default(),
            joined: Mutex::default(),
        })
    }

    pub(crate) fn telegram(&self) -> Option<Arc<Telegram>> {
        self.telegram.clone()
    }

    /// Kirish: havola egasi bilan do'st bo'lish va (yangi o'yinchi bo'lsa) taklifni yozish.
    /// Qaytadi: mukofotgacha qolgan yo'lim.
    pub async fn enter(&self, player: &PlayerInfo, inviter: Option<i64>) -> Option<RefProgress> {
        if let Some(inviter) = inviter {
            match self.bank.refer(player.id, inviter).await {
                Ok(true) => {
                    tracing::info!(invitee = player.id, inviter, "havola bilan yangi o'yinchi");
                    self.tell_joined(player, inviter).await;
                }
                Ok(false) => {}
                Err(e) => tracing::warn!(error = ?e, "taklif yozilmadi"),
            }
        }
        self.bank.my_ref(player.id).await.unwrap_or_else(|e| {
            tracing::warn!(error = ?e, "taklif holati o'qilmadi");
            None
        })
    }

    async fn tell_joined(&self, player: &PlayerInfo, inviter: i64) {
        let who = Person { id: player.id, name: player.name.clone(), photo: player.photo.clone() };
        let msg = ServerMsg::FriendJoined { who, goal: REF_GOAL, reward: REF_REWARD, first: REF_FIRST };
        if self.hub.send(inviter, &msg) || !pass(&self.joined, inviter, JOINED_GAP) {
            return;
        }
        let (first, rest) = (thousands(REF_FIRST), thousands(REF_REWARD - REF_FIRST));
        self.write(inviter, |lang| {
            let name = friend_name(&player.name, lang);
            match lang {
                Lang::Uz => (
                    format!(
                        "🎉 {name} sizning havolangiz bilan o‘yinga kirdi!\n\n\
                     Birinchi o‘yinidan keyin ikkalangizga {first} tangadan, {REF_GOAL} ta o‘yindan keyin yana {rest} tangadan. Birga o‘ynab ko‘ring."
                    ),
                    "🃏 Birga o‘ynash",
                ),
                Lang::Ru => (
                    format!(
                        "🎉 {name} теперь в игре по вашей ссылке!\n\n\
                     После первой партии каждый из вас получит по {first} монет, после {REF_GOAL} партий ещё по {rest}. Сыграйте вместе."
                    ),
                    "🃏 Сыграть вместе",
                ),
                Lang::En => (
                    format!(
                        "🎉 {name} joined the game with your link!\n\n\
                     After the first game you both get {first} coins, after {REF_GOAL} games {rest} more. Play together."
                    ),
                    "🃏 Play together",
                ),
            }
        })
        .await;
    }

    /// Do'st birinchi o'yinini o'ynadi: taklif qilganga mukofotning birinchi qismi.
    async fn tell_first(&self, invitee: i64, inviter: i64, games: i32, balance: i64) {
        let Ok(Some(who)) = self.bank.person(invitee).await else { return };
        let msg = ServerMsg::FriendFirst { who: who.clone(), reward: REF_FIRST, balance };
        if self.hub.send(inviter, &msg) {
            return;
        }
        let (first, rest, more) = (thousands(REF_FIRST), thousands(REF_REWARD - REF_FIRST), REF_GOAL - games);
        self.write(inviter, |lang| {
            let name = friend_name(&who.name, lang);
            match lang {
                Lang::Uz => (
                    format!("🎁 {name} o‘ynab ko‘rdi: sizga {first} tanga!\n\nYana {more} ta o‘yin o‘ynasa, ikkalangizga yana {rest} tangadan. Birga o‘ynang."),
                    "🃏 Birga o‘ynash",
                ),
                Lang::Ru => (
                    format!("🎁 {name} уже в игре: вам {first} монет!\n\nОсталось партий: {more} — и каждому из вас ещё по {rest}. Сыграйте вместе."),
                    "🃏 Сыграть вместе",
                ),
                Lang::En => (
                    format!("🎁 {name} has played: {first} coins for you!\n\nGames to go: {more} — and you both get {rest} more. Play together."),
                    "🃏 Play together",
                ),
            }
        })
        .await;
    }

    async fn tell_paid(&self, invitee: i64, inviter: i64, paid: &RefPaid) {
        let Ok(Some(who)) = self.bank.person(invitee).await else { return };
        let msg = ServerMsg::FriendReward {
            who: who.clone(),
            reward: paid.coins,
            count: paid.count,
            steps: paid.steps.clone(),
            gold: paid.gold,
            balance: paid.inviter_balance,
        };
        if self.hub.send(inviter, &msg) {
            return;
        }
        let extra: i64 = paid.steps.iter().map(|s| s.coins).sum();
        let gift = paid.steps.iter().any(|s| s.item.is_some());
        let next = REF_STEPS.iter().find(|s| s.n > paid.count).map(|s| (s.n - paid.count, thousands(s.coins)));
        let (coins, count, bonus) = (thousands(paid.coins), paid.count, thousands(extra));
        self.write(inviter, |lang| {
            let name = friend_name(&who.name, lang);
            let mut t = match lang {
                Lang::Uz => format!("🎁 {name} {REF_GOAL} ta o‘yin o‘ynadi: sizga {coins} tanga!"),
                Lang::Ru => format!("🎁 {name}: {REF_GOAL} партии сыграны, вам {coins} монет!"),
                Lang::En => format!("🎁 {name} has played {REF_GOAL} games: {coins} coins for you!"),
            };
            if extra > 0 {
                t += &match lang {
                    Lang::Uz => format!("\n⭐ {count} ta do‘st uchun yana {bonus} tanga"),
                    Lang::Ru => format!("\n⭐ За {count} друзей ещё {bonus} монет"),
                    Lang::En => format!("\n⭐ {count} friends: {bonus} coins more"),
                };
                if gift {
                    t += match lang {
                        Lang::Uz => " va maxsus bezak",
                        Lang::Ru => " и особое оформление",
                        Lang::En => " and an exclusive design",
                    };
                }
            }
            if let Some((left, coins)) = &next {
                t += &match lang {
                    Lang::Uz => format!("\n\nYana {left} ta do‘st — {coins} tanga."),
                    Lang::Ru => format!("\n\nЕщё друзей: {left} — и {coins} монет ваши."),
                    Lang::En => format!("\n\n{left} more to go for {coins} coins."),
                };
            }
            let dots = gold_dots(count);
            t += &match (lang, paid.gold) {
                (Lang::Uz, true) => format!("\n\n👑 Siz endi oltin a’zosiz! {GOLD_DAYS} kun: oltin ramka va kunlik sovg‘a ×{GOLD_DAILY}."),
                (Lang::Ru, true) => format!("\n\n👑 Теперь у вас золотой статус! {GOLD_DAYS} дней: золотая рамка и ежедневный подарок ×{GOLD_DAILY}."),
                (Lang::En, true) => format!("\n\n👑 You are a gold member now! {GOLD_DAYS} days: a golden frame and ×{GOLD_DAILY} daily gifts."),
                (Lang::Uz, false) => format!("\n👑 Oltin a’zolik: {dots}"),
                (Lang::Ru, false) => format!("\n👑 Золотой статус: {dots}"),
                (Lang::En, false) => format!("\n👑 Gold membership: {dots}"),
            };
            let button = match lang {
                Lang::Uz => "👥 Do‘stlarim",
                Lang::Ru => "👥 Мои друзья",
                Lang::En => "👥 My friends",
            };
            (t, button)
        })
        .await;
    }

    /// Do'stlar ekranini ochadigan tugma bilan shaxsiy xabar (o'yinchi tilida).
    async fn write(&self, player: i64, text: impl FnOnce(Lang) -> (String, &'static str)) {
        let Some(tg) = self.telegram.as_ref() else { return };
        let lang = match self.bank.contact(player).await {
            Ok(Some((lang, _))) => Lang::from_code(lang.as_deref()),
            _ => return,
        };
        let (text, button) = text(lang);
        let tg = Arc::clone(tg);
        // Telegram sekin bo'lsa ham hech kim kutmaydi: na kirayotgan yangi do'st, na o'yini tugagan stol.
        tokio::spawn(async move {
            let link = Start { friends: true, ..Start::default() };
            if let Err(e) = tg.send_app_message(player, &text, button, &link).await {
                tracing::debug!(error = %e, "do'stlar xabari yuborilmadi");
            }
        });
    }

    /// Do'stni (yoki ochiq stolga hozir ilovada turgan odamni) chaqirish.
    /// Qaytadi: `online`, `telegram`, `busy`, `away` yoki `no`.
    pub async fn call(
        &self,
        from: &PlayerInfo,
        to: i64,
        table: &TableSummary,
        busy: bool,
    ) -> Result<&'static str, ApiError> {
        if table.stage != Stage::Waiting || table.seated >= table.settings.players {
            return Err(ApiError::new(ErrorCode::Started, "stolda bo'sh o'rin yo'q"));
        }
        let friend = self.bank.pair_score(from.id, to).await?.is_some();
        if !friend && (table.settings.mode != TableMode::Public || to == from.id) {
            return Err(ApiError::new(ErrorCode::Forbidden, "faqat do'stlarni chaqirish mumkin"));
        }
        let Some((lang, allowed)) = self.bank.contact(to).await? else { return Ok("no") };
        if !allowed {
            return Ok("no");
        }
        let s = &table.settings;
        let early = || ApiError::new(ErrorCode::Limit, "do'stingiz hozirgina chaqirilgan");
        if self.hub.is_online(to) {
            // O'yinchi chaqiruvni ko'rmaydi: chaqirgan odam ham buni bilsin.
            if busy {
                return Ok("busy");
            }
            if !pass(&self.calls, (from.id, to), if friend { CALL_GAP_ONLINE } else { CALL_GAP_STRANGER }) {
                return Err(early());
            }
            // Begonalar birin-ketin chaqirib bezovta qilmasin.
            if !friend && !pass(&self.nudged, to, NUDGE_GAP) {
                return Ok("busy");
            }
            let who = Person { id: from.id, name: from.name.clone(), photo: from.photo.clone() };
            let msg = ServerMsg::FriendCall {
                from: who,
                code: table.code.clone(),
                game: s.game,
                players: s.players,
                stake: s.stake,
                voice: s.voice,
            };
            if self.hub.send(to, &msg) {
                return Ok("online");
            }
        }
        if !friend {
            return Ok("away");
        }
        let Some(tg) = self.telegram.as_ref() else { return Ok("no") };
        if !pass(&self.calls, (from.id, to), CALL_GAP_CHAT) || !pass(&self.called, to, CALLED_GAP) {
            return Err(early());
        }
        let lang = Lang::from_code(lang.as_deref());
        let (name, stake) = (friend_name(&from.name, lang), thousands(i64::from(s.stake)));
        let (text, button) = match (lang, s.game) {
            (Lang::Uz, g) => (
                format!(
                    "🃏 {name} sizni {} o‘ynashga chaqiryapti!\n\n🪙 Tikish: {stake} tanga",
                    if g == GameKind::Bura { "Bura" } else { "Durak" }
                ),
                "🃏 Stolga o‘tirish",
            ),
            (Lang::Ru, g) => (
                format!(
                    "🃏 {name} зовёт вас сыграть в {}!\n\n🪙 Ставка: {stake} монет",
                    if g == GameKind::Bura { "Буру" } else { "Дурака" }
                ),
                "🃏 Сесть за стол",
            ),
            (Lang::En, g) => (
                format!(
                    "🃏 {name} is calling you to play {}!\n\n🪙 Stake: {stake} coins",
                    if g == GameKind::Bura { "Bura" } else { "Durak" }
                ),
                "🃏 Take a seat",
            ),
        };
        let talk = match lang {
            _ if !s.voice => "",
            Lang::Uz => "\n🎤 Ovozli stol: gaplashib o‘ynaysiz",
            Lang::Ru => "\n🎤 Голосовой стол: можно говорить",
            Lang::En => "\n🎤 Voice table: talk while you play",
        };
        let text = text + talk;
        let link = Start { join: Some(table.code.clone()), ..Start::default() };
        match tg.send_app_message(to, &text, button, &link).await {
            Ok(()) => Ok("telegram"),
            Err(e) => {
                tracing::debug!(error = %e, "chaqiruv xabari yuborilmadi");
                Ok("no")
            }
        }
    }

    /// O'yin tugadi: har kimga umumiy hisobi, do'stlar hisobi va taklif mukofoti.
    pub async fn game_over(&self, g: &Finished) {
        let online = g.outcome.len() > 1;
        let now = unix_secs();
        // O'zaro hisob: yutgan va yutqazganlar orasida.
        let mut score: HashMap<i64, (i32, i32)> = HashMap::new();
        for (i, &(a, a_won)) in g.outcome.iter().enumerate() {
            for &(b, b_won) in &g.outcome[i + 1..] {
                let winner = match (a_won, b_won) {
                    (true, false) => Some(a),
                    (false, true) => Some(b),
                    _ => None,
                };
                match self.bank.pair_game(a, b, winner, g.private).await {
                    Ok(Some((x, y))) if g.outcome.len() == 2 => {
                        score.insert(a, (x, y));
                        score.insert(b, (y, x));
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = ?e, "o'zaro hisob yozilmadi"),
                }
            }
        }
        for &(pid, won) in &g.outcome {
            match self.bank.game_stats(pid, won, online, now).await {
                Ok(stats) => {
                    let score = score.get(&pid).copied();
                    self.hub.send(pid, &ServerMsg::GameDone { code: g.code.clone(), stats, score });
                }
                Err(e) => tracing::warn!(error = ?e, "o'yinchi hisobi yozilmadi"),
            }
        }
        if online || g.ai_lost {
            self.battles.game_over(&g.outcome, g.ai_lost).await;
        }
        for &pid in &g.played {
            let r = match self.bank.ref_game(pid).await {
                Ok(Some(r)) => r,
                Ok(None) => continue,
                Err(e) => {
                    tracing::warn!(error = ?e, "taklif hisobi yozilmadi");
                    continue;
                }
            };
            self.hub.send(
                pid,
                &ServerMsg::RefProgress {
                    games: r.games,
                    goal: REF_GOAL,
                    reward: r.paid.as_ref().map_or(REF_FIRST, |p| p.coins),
                    left: if r.paid.is_some() { 0 } else { REF_REWARD - REF_FIRST },
                    balance: r.paid.as_ref().map(|p| p.invitee_balance).or(r.first.map(|f| f.0)),
                },
            );
            if let Some((_, balance)) = r.first {
                tracing::info!(invitee = pid, inviter = r.inviter, "taklif mukofotining birinchi qismi berildi");
                self.tell_first(pid, r.inviter, r.games, balance).await;
            }
            if let Some(paid) = &r.paid {
                tracing::info!(invitee = pid, inviter = r.inviter, count = paid.count, "taklif mukofoti berildi");
                self.tell_paid(pid, r.inviter, paid).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_calls_wait() {
        let m = Mutex::new(HashMap::new());
        let gap = Duration::from_millis(30);
        assert!(pass(&m, (1, 2), gap));
        assert!(!pass(&m, (1, 2), gap), "hozirgina chaqirilgan");
        assert!(pass(&m, (1, 3), gap), "boshqa do'st");
        std::thread::sleep(Duration::from_millis(40));
        assert!(pass(&m, (1, 2), gap));
    }
}
