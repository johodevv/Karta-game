use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Currency {
    Sc,
    Diamond,
}
impl Currency {
    pub fn code(self) -> &'static str {
        match self {
            Self::Sc => "sc",
            Self::Diamond => "diamond",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Product {
    pub code: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub currency: Currency,
    pub price: i64,
    pub category: &'static str,
}

pub const PRODUCTS: &[Product] = &[
    Product {
        code: "protection",
        name: "Himoya",
        description: "Bir hujumdan asraydi",
        currency: Currency::Sc,
        price: 100,
        category: "protection",
    },
    Product {
        code: "fake_document",
        name: "Soxta hujjat",
        description: "Tekshiruvda Aholi bo‘lib ko‘rinasiz",
        currency: Currency::Sc,
        price: 150,
        category: "protection",
    },
    Product {
        code: "reset_stats",
        name: "Statistikani tiklash",
        description: "O‘yin statistikasi noldan boshlanadi",
        currency: Currency::Sc,
        price: 500,
        category: "service",
    },
    Product {
        code: "mask",
        name: "Niqob",
        description: "Halok bo‘lganda rolingiz yashirin qoladi",
        currency: Currency::Diamond,
        price: 1,
        category: "protection",
    },
    Product {
        code: "rifle",
        name: "Miltiq",
        description: "Kunduz bir marta /shoot",
        currency: Currency::Diamond,
        price: 1,
        category: "protection",
    },
    Product {
        code: "vote_protection",
        name: "Ovoz himoyasi",
        description: "Osilishdan bir marta asraydi",
        currency: Currency::Diamond,
        price: 1,
        category: "protection",
    },
    Product {
        code: "killer_protection",
        name: "Qotildan himoya",
        description: "Qotil hujumidan asraydi",
        currency: Currency::Diamond,
        price: 2,
        category: "protection",
    },
    Product {
        code: "wanderer_protection",
        name: "Kezuvchidan himoya",
        description: "Tungi blokdan asraydi",
        currency: Currency::Diamond,
        price: 2,
        category: "protection",
    },
    Product {
        code: "gift_protection",
        name: "Sovg‘a himoyasi",
        description: "Grinchdan bir marta asraydi",
        currency: Currency::Diamond,
        price: 1,
        category: "protection",
    },
    Product {
        code: "helmet",
        name: "Konchi dubulg‘asi",
        description: "O‘lim g‘oridan bir marta asraydi",
        currency: Currency::Diamond,
        price: 1,
        category: "protection",
    },
    Product {
        code: "bunker_lottery",
        name: "Qur’a qalqoni",
        description: "Teng ovozdagi qur’adan asraydi",
        currency: Currency::Sc,
        price: 40,
        category: "bunker",
    },
    Product {
        code: "bunker_key",
        name: "Muhim karta",
        description: "Vazifa uchun zarur mutaxassisni asraydi",
        currency: Currency::Sc,
        price: 70,
        category: "bunker",
    },
    Product {
        code: "bunker_vote",
        name: "Ovoz qalqoni",
        description: "Bunker ovozida chiqarilishdan bir marta asraydi",
        currency: Currency::Sc,
        price: 100,
        category: "bunker",
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct StarPackage {
    pub code: &'static str,
    pub currency: Currency,
    pub amount: i64,
    pub stars: i32,
}
pub const STAR_PACKAGES: &[StarPackage] = &[
    StarPackage {
        code: "sc_600",
        currency: Currency::Sc,
        amount: 600,
        stars: 7,
    },
    StarPackage {
        code: "sc_3000",
        currency: Currency::Sc,
        amount: 3000,
        stars: 35,
    },
    StarPackage {
        code: "sc_6000",
        currency: Currency::Sc,
        amount: 6000,
        stars: 70,
    },
    StarPackage {
        code: "sc_18000",
        currency: Currency::Sc,
        amount: 18000,
        stars: 210,
    },
    StarPackage {
        code: "sc_60000",
        currency: Currency::Sc,
        amount: 60000,
        stars: 700,
    },
    StarPackage {
        code: "diamond_5",
        currency: Currency::Diamond,
        amount: 5,
        stars: 35,
    },
    StarPackage {
        code: "diamond_10",
        currency: Currency::Diamond,
        amount: 10,
        stars: 70,
    },
    StarPackage {
        code: "diamond_30",
        currency: Currency::Diamond,
        amount: 30,
        stars: 210,
    },
    StarPackage {
        code: "diamond_100",
        currency: Currency::Diamond,
        amount: 100,
        stars: 700,
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct Achievement {
    pub code: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub metric: &'static str,
    pub target: i64,
}
pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement {
        code: "first_win",
        name: "Birinchi g‘alaba",
        description: "Birinchi marta g‘olib bo‘ldingiz",
        metric: "won",
        target: 1,
    },
    Achievement {
        code: "ten_wins",
        name: "G‘oliblar safida",
        description: "10 marta g‘olib bo‘ldingiz",
        metric: "won",
        target: 10,
    },
    Achievement {
        code: "fifty_wins",
        name: "Chempion",
        description: "50 marta g‘olib bo‘ldingiz",
        metric: "won",
        target: 50,
    },
    Achievement {
        code: "ten_games",
        name: "Faol o‘yinchi",
        description: "10 ta o‘yin o‘ynadingiz",
        metric: "played",
        target: 10,
    },
    Achievement {
        code: "fifty_games",
        name: "Veteran",
        description: "50 ta o‘yin o‘ynadingiz",
        metric: "played",
        target: 50,
    },
    Achievement {
        code: "hundred_games",
        name: "Afsona",
        description: "100 ta o‘yin o‘ynadingiz",
        metric: "played",
        target: 100,
    },
    Achievement {
        code: "streak_three",
        name: "Olov seriyasi",
        description: "3 g‘alaba ketma-ket",
        metric: "streak",
        target: 3,
    },
    Achievement {
        code: "streak_five",
        name: "To‘xtatib bo‘lmas",
        description: "5 g‘alaba ketma-ket",
        metric: "streak",
        target: 5,
    },
    Achievement {
        code: "mafia_twenty",
        name: "Mafia ustasi",
        description: "20 marta Mafia rolida",
        metric: "role_mafia",
        target: 20,
    },
    Achievement {
        code: "doctor_twenty",
        name: "Tabib",
        description: "20 marta Doktor rolida",
        metric: "role_doctor",
        target: 20,
    },
    Achievement {
        code: "commissioner_twenty",
        name: "Tergovchi",
        description: "20 marta Komissar rolida",
        metric: "role_commissioner",
        target: 20,
    },
    Achievement {
        code: "rich",
        name: "Boy o‘yinchi",
        description: "500 SC yig‘dingiz",
        metric: "sc",
        target: 500,
    },
    Achievement {
        code: "referrer",
        name: "Targ‘ibotchi",
        description: "5 do‘st taklif qildingiz",
        metric: "referrals",
        target: 5,
    },
];

pub fn product(code: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.code == code)
}
pub fn star_package(code: &str) -> Option<&'static StarPackage> {
    STAR_PACKAGES.iter().find(|p| p.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_prices_and_packages_match_reference() {
        assert_eq!(product("protection").unwrap().price, 100);
        assert_eq!(product("bunker_lottery").unwrap().price, 40);
        assert_eq!(star_package("sc_600").unwrap().stars, 7);
        assert_eq!(ACHIEVEMENTS.len(), 13);
        assert!(product("invented").is_none());
    }
}
