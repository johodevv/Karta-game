//! Bura: 36 karta, qo'lda 4 ta, jami 120 ochko.
//!
//! Qoidalar manbasi: outputs/KartaXona-TZ.md, 12-bo'lim, va
//! outputs/Burkozel-tahlil.md, 2-bo'lim. Qoidalar bo'yicha qabul qilingan
//! taxminlar server/crates/core/README.md da yozilgan.

mod deal;
mod series;

pub use deal::{Combination, ComboLead, Deal, DealView, Event, PlayView, TrickView};
pub use series::{penalty_for, Series, SeriesStatus, Standing};

use crate::card::{Card, Rank, Suit};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Har bir o'yinchining qo'lidagi kartalar soni.
pub const HAND_SIZE: usize = 4;
/// Bir tarqatishdagi jami ochko.
pub const TOTAL_POINTS: u32 = 120;

/// Stol sozlamalari.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuraConfig {
    /// 2, 3 yoki 4 o'yinchi.
    pub players: usize,
    /// Seriya chegarasi: 6, 8 yoki 12 jarima.
    pub penalty_limit: u32,
    /// Yopiq tashlash: yutmagan javob kartalari boshqalarga orqasi bilan ko'rinadi.
    pub closed_discards: bool,
    /// Sheriklik 2×2 (faqat 4 kishida). Sheriklar qarama-qarshi o'tiradi:
    /// 0 va 2 o'rin bir juft, 1 va 3 o'rin ikkinchi juft. Juftning ochkolari
    /// qo'shiladi va ikki kishilik jarima jadvali ishlaydi (TZ 12-bo'lim).
    #[serde(default)]
    pub teams: bool,
}

impl Default for BuraConfig {
    fn default() -> Self {
        BuraConfig { players: 2, penalty_limit: 12, closed_discards: false, teams: false }
    }
}

impl BuraConfig {
    pub fn validate(&self) -> Result<(), BuraError> {
        if !(2..=4).contains(&self.players) {
            return Err(BuraError::BadConfig("o'yinchilar soni 2, 3 yoki 4 bo'lishi kerak"));
        }
        if ![6, 8, 12].contains(&self.penalty_limit) {
            return Err(BuraError::BadConfig("jarima chegarasi 6, 8 yoki 12 bo'lishi kerak"));
        }
        if self.teams && self.players != 4 {
            return Err(BuraError::BadConfig("sheriklik faqat 4 kishida"));
        }
        Ok(())
    }

    /// Sheriklikda o'yinchining sherigi (qarama-qarshi o'rin).
    pub fn partner(&self, seat: usize) -> Option<usize> {
        (self.teams && seat < 4).then_some((seat + 2) % 4)
    }
}

/// Yurish rad etilish sabablari. Matnlar o'yinchiga tarjima qilinadigan
/// kalit sifatida ishlatiladi, server ularni foydalanuvchi tiliga o'giradi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuraError {
    BadConfig(&'static str),
    BadDeck,
    DealOver,
    NotYourTurn,
    NoSuchSeat,
    EmptyMove,
    TooManyCards,
    DuplicateCard,
    CardNotInHand(Card),
    MixedSuits,
    WrongCount { expected: usize },
}

impl fmt::Display for BuraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuraError::BadConfig(why) => write!(f, "noto'g'ri sozlama: {why}"),
            BuraError::BadDeck => write!(f, "dasta 36 ta takrorsiz kartadan iborat bo'lishi kerak"),
            BuraError::DealOver => write!(f, "tarqatish tugagan"),
            BuraError::NotYourTurn => write!(f, "hozir sizning navbatingiz emas"),
            BuraError::NoSuchSeat => write!(f, "bunday o'rin yo'q"),
            BuraError::EmptyMove => write!(f, "kamida bitta karta tanlang"),
            BuraError::TooManyCards => write!(f, "ko'pi bilan 4 ta karta bilan yuriladi"),
            BuraError::DuplicateCard => write!(f, "bitta karta ikki marta tanlangan"),
            BuraError::CardNotInHand(c) => write!(f, "{c} qo'lingizda yo'q"),
            BuraError::MixedSuits => write!(f, "bir mastdagi kartalar bilan yuriladi"),
            BuraError::WrongCount { expected } => write!(f, "{expected} ta karta tashlash kerak"),
        }
    }
}

impl std::error::Error for BuraError {}

/// Bura'dagi kuch tartibi: 6, 7, 8, 9, J, Q, K, 10, A.
pub fn strength(rank: Rank) -> u8 {
    match rank {
        Rank::Six => 0,
        Rank::Seven => 1,
        Rank::Eight => 2,
        Rank::Nine => 3,
        Rank::Jack => 4,
        Rank::Queen => 5,
        Rank::King => 6,
        Rank::Ten => 7,
        Rank::Ace => 8,
    }
}

/// Karta ochkosi: A 11, 10 10, K 4, Q 3, J 2, qolganlari 0.
pub fn points(rank: Rank) -> u32 {
    match rank {
        Rank::Ace => 11,
        Rank::Ten => 10,
        Rank::King => 4,
        Rank::Queen => 3,
        Rank::Jack => 2,
        _ => 0,
    }
}

pub fn sum_points(cards: &[Card]) -> u32 {
    cards.iter().map(|c| points(c.rank)).sum()
}

/// Bitta karta boshqasini yopadimi: o'sha mastdagi kattaroq karta yoki
/// kozir bo'lmagan kartaga qarshi kozir.
pub fn card_beats(attacker: Card, defended: Card, trump: Suit) -> bool {
    if attacker.suit == defended.suit {
        strength(attacker.rank) > strength(defended.rank)
    } else {
        attacker.suit == trump
    }
}

/// Javob to'plami hozirgi eng kuchli to'plamdagi har bir kartani alohida
/// kartasi bilan yopadimi. Kartalar soni 4 tadan oshmagani uchun barcha
/// moslashtirishlar to'liq tekshiriladi.
pub fn set_beats(response: &[Card], best: &[Card], trump: Suit) -> bool {
    if response.len() != best.len() || response.is_empty() {
        return false;
    }
    fn assign(i: usize, best: &[Card], response: &[Card], used: &mut [bool], trump: Suit) -> bool {
        if i == best.len() {
            return true;
        }
        for j in 0..response.len() {
            if !used[j] && card_beats(response[j], best[i], trump) {
                used[j] = true;
                if assign(i + 1, best, response, used, trump) {
                    return true;
                }
                used[j] = false;
            }
        }
        false
    }
    let mut used = vec![false; response.len()];
    assign(0, best, response, &mut used, trump)
}
