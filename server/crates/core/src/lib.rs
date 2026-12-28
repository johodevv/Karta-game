//! KartaXona o'yin qoidalari dvigateli.
//!
//! Bu crate tarmoq, baza va vaqtni bilmaydi. U faqat o'yin holatini saqlaydi,
//! yurishni tekshiradi va natijani hisoblaydi. Kartalarni aralashtirish
//! chaqiruvchining vazifasi: dvigatel tayyor tartibdagi dastani qabul qiladi,
//! shuning uchun testlar va qayta tiklash aniq takrorlanadi.

pub mod ai;
pub mod bot;
pub mod bura;
pub mod card;
pub mod durak;
mod quick;
mod tree;

pub use card::{Card, CardParseError, Rank, Suit};
