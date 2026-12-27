//! Ovozli stol: o'yinchilar ulangan holda gaplashib o'ynaydi.
//!
//! Ovoz telefondan telefonga to'g'ridan-to'g'ri boradi (WebRTC), server uni eshitmaydi va saqlamaydi.
//! Server faqat kim suhbatda ekanini aytadi va ulanish ma'lumotini (`voice_signal`) kerakli odamga
//! uzatadi. Suhbatni stoldagi hamma eshitadi, shuning uchun yashirincha kelishib bo'lmaydi. Ochiq
//! stolda faqat 2 kishi, do'stlar stolida 4 tagacha.
//!
//! Shikoyat: suhbatdoshni bir haftada 3 xil odam yozsa, u bir kun gapira olmaydi (eshita oladi).

use serde::{Deserialize, Serialize};

use crate::bank::{Bank, BankError, Store};
use crate::protocol::{TableMode, TableSettings, VoicePeer};

/// Ovozli stol kimlarga ochiq (admin panel).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceMode {
    Off,
    /// Faqat do'stlar stolida.
    #[default]
    Friends,
    /// Ochiq stolda ham.
    All,
}

impl VoiceMode {
    pub fn from_code(n: i64) -> VoiceMode {
        match n {
            0 => VoiceMode::Off,
            2 => VoiceMode::All,
            _ => VoiceMode::Friends,
        }
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn allows(self, s: &TableSettings) -> bool {
        !s.voice || self == VoiceMode::All || (self == VoiceMode::Friends && s.mode == TableMode::Friends)
    }
}

/// Bir haftada shuncha xil odam shikoyat qilsa...
const REPORTS: i64 = 3;
const REPORT_TTL: i64 = 7 * 86_400;
/// ...shuncha vaqt gapira olmaydi.
pub const BAN: i64 = 86_400;
/// Bitta ulanish ma'lumoti (SDP va manzillar) bundan katta bo'lmaydi.
pub const SIGNAL_MAX: usize = 12 * 1024;

/// Suhbatdagi bitta ulanish. Raqami ulanish raqami: qayta ulangan odam yangi suhbatdosh hisoblanadi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Voice {
    conn: u64,
    player: i64,
    mic: bool,
}

/// Bitta stoldagi suhbat.
#[derive(Debug, Default)]
pub struct Room {
    list: Vec<Voice>,
    /// Shu stolda mikrofonini yoqqanlar: faqat ular ustidan shikoyat qilinadi.
    spoke: Vec<i64>,
}

impl Room {
    /// Kirish yoki mikrofonni yoqib-o'chirish. O'yinchining oldingi ulanishi suhbatdan chiqadi.
    pub fn enter(&mut self, conn: u64, player: i64, mic: bool) {
        if mic && !self.spoke.contains(&player) {
            self.spoke.push(player);
        }
        match self.list.iter_mut().find(|v| v.conn == conn) {
            Some(v) => v.mic = mic,
            None => {
                self.list.retain(|v| v.player != player);
                self.list.push(Voice { conn, player, mic });
            }
        }
    }

    /// `true`: suhbatda edi.
    pub fn leave(&mut self, conn: u64) -> bool {
        let before = self.list.len();
        self.list.retain(|v| v.conn != conn);
        self.list.len() != before
    }

    pub fn silence(&mut self, player: i64) {
        self.list.iter_mut().filter(|v| v.player == player).for_each(|v| v.mic = false);
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn has(&self, conn: u64) -> bool {
        self.list.iter().any(|v| v.conn == conn)
    }

    pub fn spoke(&self, player: i64) -> bool {
        self.spoke.contains(&player)
    }

    pub fn conns(&self) -> Vec<u64> {
        self.list.iter().map(|v| v.conn).collect()
    }

    pub fn peers(&self, seat_of: impl Fn(i64) -> Option<usize>) -> Vec<VoicePeer> {
        self.list
            .iter()
            .filter_map(|v| seat_of(v.player).map(|seat| VoicePeer { id: v.conn, seat, mic: v.mic }))
            .collect()
    }
}

/// Xotiradagi daftar uchun: shikoyatlar (kimga, kimdan) va taqiqlar.
#[derive(Default)]
pub struct VoiceMem {
    reports: std::collections::HashMap<(i64, i64), i64>,
    bans: std::collections::HashMap<i64, i64>,
}

impl Bank {
    /// Gapirish taqiqi tugashiga qolgan soniyalar (0: taqiq yo'q). Chati yopilgan odam ham gapirmaydi.
    pub async fn voice_ban_left(&self, player: i64, now: i64) -> Result<i64, BankError> {
        let until = match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").voice.bans.get(&player).copied(),
            Store::Pg(pool) => {
                sqlx::query_scalar("select until_at from voice_bans where player_id = $1")
                    .bind(player)
                    .fetch_optional(pool)
                    .await?
            }
        };
        let left = (until.unwrap_or(0) - now).max(0);
        Ok(if left == 0 && self.chat_banned(player).await? { BAN } else { left })
    }

    /// Suhbatdosh ustidan shikoyat. `true`: shikoyatlar yetarli bo'ldi va u bir kunga jim qilindi.
    pub async fn voice_report(&self, target: i64, from: i64, now: i64) -> Result<bool, BankError> {
        let since = now - REPORT_TTL;
        match &self.store {
            Store::Memory(m) => {
                let v = &mut m.lock().expect("qulf").voice;
                v.reports.insert((target, from), now);
                if v.reports.iter().filter(|((t, _), &at)| *t == target && at > since).count() < REPORTS as usize {
                    return Ok(false);
                }
                v.reports.retain(|(t, _), _| *t != target);
                v.bans.insert(target, now + BAN);
                Ok(true)
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                // Bir odam ustidan ikki shikoyat bir vaqtda kelsa navbat bilan sanaladi.
                sqlx::query("select 1 from players where id = $1 for update").bind(target).execute(&mut *tx).await?;
                sqlx::query(
                    "insert into voice_reports (target, reporter, at) values ($1, $2, $3)
                     on conflict (target, reporter) do update set at = excluded.at",
                )
                .bind(target)
                .bind(from)
                .bind(now)
                .execute(&mut *tx)
                .await?;
                let n: i64 = sqlx::query_scalar("select count(*) from voice_reports where target = $1 and at > $2")
                    .bind(target)
                    .bind(since)
                    .fetch_one(&mut *tx)
                    .await?;
                if n >= REPORTS {
                    sqlx::query("delete from voice_reports where target = $1").bind(target).execute(&mut *tx).await?;
                    sqlx::query(
                        "insert into voice_bans (player_id, until_at) values ($1, $2)
                         on conflict (player_id) do update set until_at = excluded.until_at",
                    )
                    .bind(target)
                    .bind(now + BAN)
                    .execute(&mut *tx)
                    .await?;
                }
                tx.commit().await?;
                Ok(n >= REPORTS)
            }
        }
    }

    pub async fn set_voice_mode(&self, mode: VoiceMode) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.voice = mode,
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (voice) values ($1)
                           on conflict (id) do update set voice = excluded.voice";
                sqlx::query(sql).bind(i32::from(mode.code())).execute(pool).await?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_talks_from_one_connection() {
        let mut r = Room::default();
        r.enter(1, 10, false);
        r.enter(2, 20, true);
        r.enter(3, 10, false); // ilovani qayta ochdi
        assert_eq!(r.conns(), [2, 3]);
        assert!(!r.has(1) && r.spoke(20) && !r.spoke(10));
        r.enter(3, 10, true);
        let seat = |p: i64| (p == 10).then_some(0);
        assert_eq!(r.peers(seat), [VoicePeer { id: 3, seat: 0, mic: true }], "stoldan ketgan ko'rinmaydi");
        r.silence(10);
        assert!(!r.peers(seat)[0].mic && r.spoke(10), "jim bo'lsa ham shikoyat qilsa bo'ladi");
        assert!(r.leave(2) && !r.leave(2));
    }

    #[test]
    fn modes_open_voice_step_by_step() {
        let set = |mode, voice| TableSettings {
            game: crate::protocol::GameKind::Durak,
            players: 2,
            mode,
            penalty_limit: 12,
            closed_discards: false,
            passing: false,
            teams: false,
            stake: 100,
            voice,
        };
        use TableMode::{Friends, Public};
        for (mode, friends, public) in
            [(VoiceMode::Off, false, false), (VoiceMode::Friends, true, false), (VoiceMode::All, true, true)]
        {
            assert_eq!(mode.allows(&set(Friends, true)), friends, "{mode:?}");
            assert_eq!(mode.allows(&set(Public, true)), public, "{mode:?}");
            assert!(mode.allows(&set(Public, false)));
            assert_eq!(VoiceMode::from_code(i64::from(mode.code())), mode);
        }
    }
}
