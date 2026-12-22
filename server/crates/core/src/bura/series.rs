//! Jarimalar seriyasi: bir necha tarqatish, chegara 6, 8 yoki 12 jarima.

use super::{BuraConfig, BuraError, TOTAL_POINTS};
use serde::{Deserialize, Serialize};

/// Bir tarqatishdagi ochko uchun jarima (TZ 12-bo'lim).
///
/// Ikki kishida: 0 → 6, 1–30 → 4, 31–59 → 2, 60 va undan ko'p → 0.
/// Uch va to'rt kishida: 0 → 6, 1–20 → 4, 21–39 → 2, 40 va undan ko'p → 0.
pub fn penalty_for(points: u32, players: usize) -> u32 {
    let (four, two) = if players == 2 { (30, 59) } else { (20, 39) };
    match points {
        0 => 6,
        p if p <= four => 4,
        p if p <= two => 2,
        _ => 0,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeriesStatus {
    InProgress,
    /// Bir nechta o'yinchi bir vaqtda chegaraga yetdi va to'liq teng.
    /// Faqat shu o'rinlar o'rtasida hal qiluvchi tarqatish o'ynaladi.
    Decider(Vec<usize>),
    Finished {
        winner: usize,
    },
}

/// Yakuniy o'rin. Bir nechta o'rin to'liq teng bo'lsa, o'rin bo'linadi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub place: usize,
    pub seats: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Series {
    config: BuraConfig,
    penalties: Vec<u32>,
    active: Vec<usize>,
    draw_debt: u32,
    next_leader: Option<usize>,
    /// Chiqib ketganlar guruhlari, eng yomoni birinchi.
    out_from_bottom: Vec<Vec<usize>>,
    status: SeriesStatus,
    deals: u32,
    /// Birinchi o'rin egalari (teng natijada bir nechta, sheriklikda juft).
    #[serde(default)]
    winners: Vec<usize>,
}

impl Series {
    pub fn new(config: BuraConfig) -> Result<Series, BuraError> {
        config.validate()?;
        Ok(Series {
            config,
            penalties: vec![0; config.players],
            active: (0..config.players).collect(),
            draw_debt: 0,
            next_leader: None,
            out_from_bottom: Vec::new(),
            status: SeriesStatus::InProgress,
            deals: 0,
            winners: Vec::new(),
        })
    }

    pub fn status(&self) -> &SeriesStatus {
        &self.status
    }
    pub fn penalties(&self) -> &[u32] {
        &self.penalties
    }
    /// Keyingi durangdan so'ng yutqazganga qo'shiladigan jarima.
    pub fn draw_debt(&self) -> u32 {
        self.draw_debt
    }
    pub fn deals_played(&self) -> u32 {
        self.deals
    }

    /// Keyingi tarqatishda qatnashadigan stol o'rinlari, tartib bilan.
    /// Tarqatish ichidagi `i`-o'rin shu ro'yxatdagi `i`-stol o'rniga mos.
    pub fn active_seats(&self) -> &[usize] {
        &self.active
    }

    /// Keyingi tarqatish uchun sozlama.
    pub fn next_deal_config(&self) -> BuraConfig {
        BuraConfig { players: self.active.len(), ..self.config }
    }

    /// Keyingi tarqatishni kim boshlaydi (tarqatish ichidagi indeks).
    /// Oldingi tarqatishdagi oxirgi olishni yutgan o'yinchi; u chiqib ketgan
    /// yoki bu birinchi tarqatish bo'lsa `None` (eng kichik kozir egasi).
    pub fn next_first_leader(&self) -> Option<usize> {
        self.next_leader.and_then(|seat| self.active.iter().position(|&s| s == seat))
    }

    /// Tugagan tarqatish natijasini yozish. `points` va `last_trick_winner`
    /// tarqatish ichidagi indekslar bilan beriladi. Qaytgan qiymat — shu
    /// tarqatishda har bir faol o'ringa yozilgan jarima.
    pub fn record_deal(&mut self, points: &[u32], last_trick_winner: usize) -> Result<Vec<u32>, BuraError> {
        if matches!(self.status, SeriesStatus::Finished { .. }) {
            return Err(BuraError::DealOver);
        }
        let n = self.active.len();
        if points.len() != n || last_trick_winner >= n || points.iter().sum::<u32>() != TOTAL_POINTS {
            return Err(BuraError::BadConfig("tarqatish natijasi seriyaga mos emas"));
        }
        self.deals += 1;
        self.next_leader = Some(self.active[last_trick_winner]);

        if let SeriesStatus::Decider(_) = self.status {
            return Ok(self.record_decider(points));
        }
        if self.config.teams {
            return Ok(self.record_teams(points));
        }

        let mut added = vec![0; n];
        if n == 2 && points[0] == points[1] {
            // 60–60: jarima yo'q, keyingi yutqazganga qo'shimcha 4.
            self.draw_debt += 4;
            return Ok(added);
        }
        for (i, &p) in points.iter().enumerate() {
            added[i] = penalty_for(p, n);
        }
        if n == 2 && self.draw_debt > 0 {
            if let Some(loser) = added.iter().position(|&a| a > 0) {
                added[loser] += self.draw_debt;
                self.draw_debt = 0;
            }
        }
        for (i, &a) in added.iter().enumerate() {
            self.penalties[self.active[i]] += a;
        }

        let limit = self.config.penalty_limit;
        let reached: Vec<usize> = (0..n).filter(|&i| self.penalties[self.active[i]] >= limit).collect();
        if reached.is_empty() {
            return Ok(added);
        }

        // Kamroq jarima, keyin oxirgi tarqatishda ko'proq ochko ustun.
        let before = self.active.clone();
        let keys: Vec<(u32, std::cmp::Reverse<u32>)> =
            (0..n).map(|i| (self.penalties[before[i]], std::cmp::Reverse(points[i]))).collect();
        if n >= 3 {
            // 3–4 kishi: kimdir chegaraga yetishi bilan seriya tugaydi, hamma
            // jarima (keyin oxirgi tarqatish ochkosi) bo'yicha o'rin oladi.
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by_key(|&i| keys[i]);
            let best = keys[order[0]];
            let top: Vec<usize> = order.iter().copied().filter(|&i| keys[i] == best).collect();
            let rest: Vec<usize> = order.iter().copied().filter(|&i| keys[i] != best).collect();
            self.eliminate(&before, &rest, &keys);
            self.winners = top.iter().map(|&i| before[i]).collect();
            self.active = self.winners.clone();
            self.status = SeriesStatus::Finished { winner: self.winners[0] };
            return Ok(added);
        }
        if reached.len() == n {
            let best = reached.iter().map(|&i| keys[i]).min().expect("bo'sh emas");
            let rest: Vec<usize> = reached.iter().copied().filter(|&i| keys[i] != best).collect();
            let top: Vec<usize> = reached.iter().copied().filter(|&i| keys[i] == best).map(|i| before[i]).collect();
            self.eliminate(&before, &rest, &keys);
            self.active = top.clone();
            self.status =
                if top.len() == 1 { SeriesStatus::Finished { winner: top[0] } } else { SeriesStatus::Decider(top) };
        } else {
            self.eliminate(&before, &reached, &keys);
            if self.active.len() == 1 {
                self.status = SeriesStatus::Finished { winner: self.active[0] };
            }
        }
        Ok(added)
    }

    /// `indices` (`before` ichidagi) o'rinlarni seriyadan chiqaradi. Teng
    /// kalitlilar bitta guruhda, yomonroq guruh birinchi yoziladi.
    fn eliminate(&mut self, before: &[usize], indices: &[usize], keys: &[(u32, std::cmp::Reverse<u32>)]) {
        let mut sorted: Vec<usize> = indices.to_vec();
        sorted.sort_by(|&a, &b| keys[b].cmp(&keys[a]));
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for i in sorted {
            match groups.last_mut() {
                Some(g) if keys[g[0]] == keys[i] => g.push(i),
                _ => groups.push(vec![i]),
            }
        }
        for g in groups {
            self.out_from_bottom.push(g.iter().map(|&i| before[i]).collect());
        }
        let removed: Vec<usize> = indices.iter().map(|&i| before[i]).collect();
        self.active.retain(|s| !removed.contains(s));
    }

    /// Sheriklik 2×2: juft ochkolari qo'shiladi, ikki kishilik jadval
    /// bo'yicha faqat yutqazgan juftga jarima yoziladi (ikkala sherikka bir
    /// xil). 60–60 da jarima yo'q, keyingi yutqazgan juftga qo'shimcha 4.
    /// Juftlardan biri chegaraga yetsa seriya tugaydi, ikkinchi juft yutadi.
    fn record_teams(&mut self, points: &[u32]) -> Vec<u32> {
        let team = [points[0] + points[2], points[1] + points[3]];
        let mut added = vec![0; 4];
        if team[0] == team[1] {
            self.draw_debt += 4;
            return added;
        }
        let loser = if team[0] < team[1] { 0 } else { 1 };
        let penalty = penalty_for(team[loser], 2) + std::mem::take(&mut self.draw_debt);
        for seat in [loser, loser + 2] {
            added[seat] = penalty;
            self.penalties[seat] += penalty;
        }
        if self.penalties[loser] >= self.config.penalty_limit {
            let winner = 1 - loser;
            self.out_from_bottom.push(vec![loser, loser + 2]);
            self.active = vec![winner, winner + 2];
            self.winners = self.active.clone();
            self.status = SeriesStatus::Finished { winner };
        }
        added
    }

    /// Sheriklikda o'rinning jufti (0 — 0 va 2 o'rinlar, 1 — 1 va 3).
    pub fn team_of(&self, seat: usize) -> Option<usize> {
        self.config.teams.then_some(seat % 2)
    }

    fn record_decider(&mut self, points: &[u32]) -> Vec<u32> {
        let max = *points.iter().max().expect("bo'sh emas");
        let leaders: Vec<usize> = (0..points.len()).filter(|&i| points[i] == max).collect();
        if leaders.len() == 1 {
            let winner = self.active[leaders[0]];
            let mut losers: Vec<(u32, usize)> =
                (0..points.len()).filter(|&i| i != leaders[0]).map(|i| (points[i], self.active[i])).collect();
            losers.sort();
            for (_, seat) in losers {
                self.out_from_bottom.push(vec![seat]);
            }
            self.active = vec![winner];
            self.status = SeriesStatus::Finished { winner };
        }
        vec![0; points.len()]
    }

    /// Yakuniy o'rinlar. Seriya tugamagan bo'lsa faqat chiqib ketganlar.
    pub fn standings(&self) -> Vec<Standing> {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        if let SeriesStatus::Finished { winner } = self.status {
            groups.push(if self.winners.is_empty() { vec![winner] } else { self.winners.clone() });
        }
        groups.extend(self.out_from_bottom.iter().rev().cloned());
        let mut place = 1;
        groups
            .into_iter()
            .map(|seats| {
                let s = Standing { place, seats };
                place += s.seats.len();
                s
            })
            .collect()
    }
}
