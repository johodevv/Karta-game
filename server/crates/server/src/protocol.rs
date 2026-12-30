//! WebSocket xabarlari. Har bir xabar — bitta JSON obyekt, `type` maydoni
//! bilan. To'liq tavsif: `crates/server/README.md`.

use kartaxona_core::bura::{DealView, Standing};
use kartaxona_core::durak::{DurakAction, DurakView};
use kartaxona_core::Card;
use serde::{Deserialize, Serialize};

use crate::admin::{AdminRow, Channel, IconTask, PlayerRow, Stats, Task};
use crate::auth::PlayerInfo;
use crate::bank::{LedgerEntry, Wallet};
use crate::friends::{FriendsView, GameStats, OnlinePerson, Person, PlayerCard, RefProgress, RefStep};
use crate::league::{BoardRow, LeagueInfo, RatingChange};
use crate::quests::Quest;
use crate::skill::Power;
use crate::sources::Source;
use crate::voice::VoiceMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Admin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameKind {
    Bura,
    Durak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableMode {
    /// Bot bilan mashq: qolgan o'rinlar darhol botlar bilan to'ladi.
    Bot,
    /// Faqat kod yoki havola orqali kiriladi.
    Friends,
    /// Ochiq stollar ro'yxatida ko'rinadi.
    Public,
}

/// Stol yaratishdagi sozlamalar. Maydonlar ixtiyoriy: berilmasa standart qiymat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableSettings {
    pub game: GameKind,
    #[serde(default = "two")]
    pub players: usize,
    pub mode: TableMode,
    /// Bura: 6, 8 yoki 12.
    #[serde(default = "twelve")]
    pub penalty_limit: u32,
    /// Bura: yutqazgan kartalar yopiq tashlanadi.
    #[serde(default)]
    pub closed_discards: bool,
    /// Durak: o'tkazish varianti.
    #[serde(default)]
    pub passing: bool,
    /// Bura, 4 kishi: sheriklik 2×2 (qarama-qarshi o'tirganlar bir juft).
    #[serde(default)]
    pub teams: bool,
    /// Har bir o'yinchining tikishi, tangada. 0 — tikishsiz. Bot stolida faqat 0.
    #[serde(default)]
    pub stake: u32,
    /// Ovozli stol: o'yinchilar gaplashib o'ynaydi, AI o'tirmaydi.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub voice: bool,
}

fn two() -> usize {
    2
}
fn twelve() -> u32 {
    12
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "game", rename_all = "snake_case")]
pub enum GameMove {
    Bura { cards: Vec<Card> },
    Durak { action: DurakAction },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Birinchi xabar: Telegram `initData` yoki ishlab chiqishda `dev:7:Ism`.
    Hello {
        init_data: String,
        /// Sahifa manzilidagi havola qiymati (`ref_15`): bot tugmasi orqali ochilganda
        /// Telegram `start_param` bermaydi.
        #[serde(default)]
        start: Option<String>,
        /// Ilovada o'zi tanlagan til: bot ham shu tilda yozadi.
        #[serde(default)]
        lang: Option<String>,
    },
    YandexSetName {
        name: String,
    },
    CreateYandexTable {
        #[serde(flatten)]
        settings: TableSettings,
    },
    CreateTable {
        #[serde(flatten)]
        settings: TableSettings,
    },
    JoinTable {
        code: String,
    },
    OpenTables,
    /// Taklifni tugmali xabar qilib ulashish (Telegram `shareMessage`). Matnni
    /// mijoz o'z tilida tuzadi; tugma stolni yoki turnirni ochadi.
    ShareInvite {
        title: String,
        text: String,
        button: String,
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        tour: Option<String>,
        /// Tugma viloyatlar jangi ekranini ochadi.
        #[serde(default)]
        battle: bool,
        /// Rasmli xabar: `invite` yoki `win` (`assets/share/<nom>.jpg`). Stol va turnir
        /// berilmasa tugma mening taklif havolamni ochadi.
        #[serde(default)]
        pic: Option<String>,
    },
    /// Viloyatlar jangi ekrani.
    Battle,
    /// Viloyatimni tanlash (birinchi ochkogacha almashtirsa bo'ladi).
    BattleJoin {
        region: String,
    },
    /// Ega: yangi jang boshlash.
    AdminBattleStart {
        days: i64,
        top_prize: i64,
        all_prize: i64,
    },
    /// Ega: jangni sovrinsiz to'xtatish.
    AdminBattleStop,
    /// Do'stlar: taklif holati, mukofot bosqichlari va haftalik reyting.
    Friends,
    /// Hozir ilovada turgan odamlar (chaqirish uchun).
    People,
    /// Do'stni kutish xonasidagi stolimga chaqirish (ilovada yoki bot xabari bilan).
    /// Do'st bo'lmagan odam faqat ochiq stolga va faqat u ilovada bo'lsa chaqiriladi.
    CallFriend {
        player: i64,
        code: String,
    },
    /// Do'stlar meni o'yinga chaqira oladimi.
    SetCalls {
        on: bool,
    },
    /// Stoldagi raqib haqida (avatari bosilganda).
    Card {
        code: String,
        seat: usize,
    },
    /// Mening kartochkam: umumiy hisob, daraja va liga. Javob `Card`, `code` bo'sh.
    Me {
        game: GameKind,
    },
    /// O'yindagi yurish. `rev` — mijoz ko'rgan holat raqami, `req` — mijoz
    /// har yurishda oshiradigan raqam (takroriy yuborishdan himoya).
    Action {
        code: String,
        rev: u64,
        req: u64,
        #[serde(rename = "move")]
        mv: GameMove,
    },
    /// O'yin tugagach "yana o'ynaymiz".
    Ready {
        code: String,
    },
    Leave {
        code: String,
    },
    /// Kutish xonasi: `on = false` «Odam kutaman» (AI kelmasin).
    AllowAi {
        code: String,
        on: bool,
        /// v=40 ilovasi mashqqa ketganda yuborardi; endi mashq AI kelishini to'smaydi va bu xabar hisobga olinmaydi.
        #[serde(default)]
        practice: bool,
    },
    /// Kutish xonasida bo'sh o'ringa o'tish (sheriklikda juftni tanlash).
    MoveSeat {
        code: String,
        seat: usize,
    },
    /// Kunlik sovg'ani olish.
    ClaimDaily,
    /// Tanga tarixi (oxirgi yozuvlar).
    History,
    /// Hamyon holatini qayta so'rash (masalan, stoldan qaytganda).
    Wallet,
    /// Liga jadvali va o'z o'rnim (`bura` yoki `durak`).
    League {
        game: GameKind,
    },
    /// Obuna vazifalari.
    Tasks,
    /// Majburiy guruhga qo'shildim: javobi `JoinOk` yoki yana `MustJoin`.
    CheckJoin,
    /// Obunani tekshirish va mukofot olish.
    CheckTask {
        id: i64,
    },
    /// O'yin belgisi telefon ekraniga qo'yildi (Telegram'ning `homeScreenAdded` hodisasi).
    IconAdded,
    /// Bajarilgan kundalik vazifa mukofotini olish.
    ClaimQuest {
        id: String,
    },
    /// Admin panel: statistika, adminlar, kanallar.
    Admin,
    AdminFind {
        query: String,
    },
    /// Faqat ega: AI bo'sh stolga necha soniyadan keyin kirsin (0: kirmasin).
    AdminAiYandexWait {
        seconds: u64,
    },
    AdminAiWait {
        seconds: u64,
    },
    /// Hozir ochiq stollar va ilovadagilar.
    AdminLive,
    /// Kunlar, o'yin turlari, faol o'yinchilar va oxirgi o'yinlar.
    AdminInsight,
    /// Faqat ega: xabar yozadigan AI uchun API kalit (bazada shifrlangan holda turadi).
    AdminAiKeyAdd {
        key: String,
    },
    AdminAiKeyRemove {
        id: i64,
    },
    /// Faqat ega: ilovada necha soniya o'ynamay turgan odamni AI chaqirsin.
    AdminAiIdle {
        seconds: u64,
    },
    /// Faqat ega: AI umumiy kuchi, keyingi o'yinlardan boshlab.
    AdminAiPower {
        power: Power,
    },
    /// Faqat ega: hech kim stol ochmagan bo'lsa AI o'zi ochib tursinmi.
    AdminAiRooms {
        on: bool,
    },
    /// Faqat ega: AI o'yinchilarni o'z stoliga chaqirsinmi (ilovada taklif, uzoqdagiga bot xabari).
    AdminAiCalls {
        on: bool,
    },
    /// Faqat ega: odam ochgan stolni bot guruhga va ilovadagilarga aytsinmi.
    AdminAnnounce {
        on: bool,
    },
    /// Admin o'z ismi va rasmini AI raqibga beradi (`on`) yoki qaytarib oladi. Faqat o'zinikini.
    AdminAiFace {
        on: bool,
    },
    /// Faqat ega.
    AdminAdd {
        player: i64,
    },
    /// Faqat ega.
    AdminRemove {
        player: i64,
    },
    /// Faqat ega: tanlangan o'yinchiga tanga berish. `nonce` — mijoz har bosishda
    /// yangisini beradi, takroriy yuborish ikki marta bermaydi.
    AdminGift {
        player: i64,
        amount: i64,
        nonce: String,
    },
    AdminAddChannel {
        chat: String,
        reward: i64,
    },
    AdminSetChannel {
        id: i64,
        active: bool,
        reward: i64,
        /// Majburiy kanal. Berilmasa o'zgarmaydi.
        #[serde(default)]
        required: Option<bool>,
    },
    /// Instagram sahifasi (nomi yoki havolasi) va uni ochgani uchun bir martalik tanga; 0: tangasiz.
    AdminSetInstagram {
        name: String,
        reward: i64,
    },
    /// Reklama havolalari va ulardan kelganlar hisobi.
    AdminSources,
    /// Kanal uchun yangi havola.
    AdminAddSource {
        name: String,
    },
    AdminRemoveSource {
        id: i32,
    },
    /// Turnirlar ro'yxati.
    Tours,
    Tour {
        id: String,
    },
    CreateTour {
        #[serde(flatten)]
        req: crate::tour::NewTour,
    },
    JoinTour {
        id: String,
    },
    LeaveTour {
        id: String,
    },
    /// Ochgan o'yinchi yoki admin: kutmasdan boshlash.
    StartTour {
        id: String,
    },
    CancelTour {
        id: String,
    },
    /// Do'kon, profil (daraja, tajriba) va tanlangan bezaklar.
    Shop,
    /// Bezak sotib olish (`table:zumrad`, `back:ikat` …).
    Buy {
        item: String,
    },
    /// Bezakni tanlash.
    Equip {
        item: String,
    },
    /// O'yin ichidagi chat: tayyor ibora (`p:3`), smaylik yoki qisqa matn.
    Chat {
        code: String,
        text: String,
    },
    /// Ovozli stol: suhbatga kirish yoki chiqish (`on`), mikrofonni yoqib-o'chirish.
    Voice {
        code: String,
        on: bool,
        #[serde(default)]
        mic: bool,
    },
    /// Suhbatdoshga ulanish ma'lumoti (WebRTC). Server ichini o'qimaydi.
    VoiceSignal {
        code: String,
        to: u64,
        data: String,
    },
    /// Suhbat holati faqat yozuv uchun: ulandi, ulanmadi, mikrofonga ruxsat yo'q.
    VoiceNote {
        code: String,
        what: VoiceWhat,
        /// `android`, `ios` va hokazo.
        #[serde(default)]
        on: String,
        /// Qanday yo'llar topilgani (`host`, `srflx`, `relay`): ulanmasa sababi shundan bilinadi.
        #[serde(default)]
        ways: String,
    },
    /// Kutish xonasida yolg'iz odam stolini ovozli yoki oddiy stolga aylantiradi.
    VoiceTable {
        code: String,
        on: bool,
    },
    /// Suhbatdosh so'kindi: shikoyat.
    VoiceReport {
        code: String,
        seat: usize,
    },
    /// Faqat ega: ovozli stol kimlarga ochiq.
    AdminVoice {
        mode: VoiceMode,
    },
    /// Admin: o'yinchiga chat taqiqi.
    AdminChatBan {
        player: i64,
        banned: bool,
    },
    Ping,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    YandexProfile {
        name: Option<String>,
    },
    YandexSession {
        token: String,
    },
    Welcome {
        player: PlayerInfo,
        /// Havoladan kelgan taklif kodi (`startapp=join_KOD`).
        invite: Option<String>,
        /// Turnir taklifi (`startapp=tour_ID`).
        #[serde(skip_serializing_if = "Option::is_none")]
        tour: Option<String>,
        /// Viloyatlar jangi havolasi bilan kelgan: o'sha ekran ochiladi.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        battle: bool,
        /// Hamyon. Tanga hisobi vaqtincha ishlamasa `null`.
        wallet: Option<Wallet>,
        /// `owner` yoki `admin`; oddiy o'yinchida yo'q.
        #[serde(skip_serializing_if = "Option::is_none")]
        admin: Option<Role>,
        /// Do'st havolasi bilan kirganman va mukofotgacha o'yinlar qolgan.
        #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
        referral: Option<RefProgress>,
        /// Birinchi marta kirish.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        new: bool,
        /// Mini App versiyasi (`index.html` dagi `app.js?v=…`): eski sahifa o'zi qayta ochiladi.
        #[serde(skip_serializing_if = "Option::is_none")]
        web: Option<String>,
        /// Ovozli stol kimlarga ochiq.
        voice: VoiceMode,
    },
    Friends {
        #[serde(flatten)]
        view: Box<FriendsView>,
    },
    /// Taklif qilingan o'yinchiga: yana bir o'yin sanaldi. `balance` bo'lsa `reward` tanga hozir berildi,
    /// `left`: yana qancha qoldi (0 — shart bajarildi).
    RefProgress {
        games: i32,
        goal: i32,
        reward: i64,
        left: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        balance: Option<i64>,
    },
    /// Taklif qilganga: havolam bilan yangi do'st kirdi.
    FriendJoined {
        who: Person,
        goal: i32,
        reward: i64,
        first: i64,
    },
    /// Taklif qilganga: do'st birinchi o'yinini o'ynadi, mukofotning birinchi qismi berildi.
    FriendFirst {
        who: Person,
        reward: i64,
        balance: i64,
    },
    /// Taklif qilganga: do'st shartni bajardi, mukofot berildi.
    FriendReward {
        who: Person,
        reward: i64,
        count: i64,
        steps: Vec<RefStep>,
        /// Oltin a'zolik berildi.
        gold: bool,
        balance: i64,
    },
    /// Do'stim meni stoliga chaqiryapti.
    FriendCall {
        from: Person,
        code: String,
        game: GameKind,
        players: usize,
        stake: u32,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        voice: bool,
    },
    /// `AdminLive` javobi. `free`: ilovada, lekin stolda emas.
    Live {
        tables: Vec<crate::insight::LiveTable>,
        free: Vec<crate::insight::LivePerson>,
    },
    /// `AdminInsight` javobi.
    Insight {
        #[serde(flatten)]
        insight: crate::insight::Insight,
        /// O'ynaganlarning nechtasi majburiy guruhda bor.
        #[serde(skip_serializing_if = "Option::is_none")]
        members: Option<crate::gate::Census>,
    },
    /// `People` javobi.
    People {
        list: Vec<OnlinePerson>,
    },
    /// `CallFriend` javobi: `online` (ilovada ko'rdi), `telegram` (bot xabar yubordi), `busy`
    /// (tikishli o'yin o'ynayapti), `away` (begona odam, ilovadan chiqib ketgan)
    /// `ai` (admin ilovada yo'q yoki band, o'rniga AI o'tiradi)
    /// yoki `no` (xabar yetkazib bo'lmadi: havola yuborish kerak).
    Called {
        player: i64,
        how: &'static str,
    },
    Card {
        code: String,
        seat: usize,
        #[serde(flatten)]
        card: Box<PlayerCard>,
    },
    /// O'yin tugadi: umumiy hisobim, ketma-ket g'alaba va raqib bilan o'zaro hisob.
    GameDone {
        code: String,
        #[serde(flatten)]
        stats: GameStats,
        /// Men va raqib (ikki kishilik o'yin, do'stlar orasida).
        #[serde(skip_serializing_if = "Option::is_none")]
        score: Option<(i32, i32)>,
    },
    /// Obuna vazifalari va kundalik vazifalar.
    Tasks {
        tasks: Vec<Task>,
        quests: Vec<Quest>,
        /// Kundalik vazifalar yangilanishigacha soniyalar.
        quests_reset_s: u64,
        /// Telefon ekraniga belgi qo'yish (bir marta).
        icon: IconTask,
    },
    /// Kundalik vazifa mukofoti olindi.
    QuestDone {
        id: String,
        reward: i64,
        balance: i64,
    },
    /// Olinmagan mukofotlar soni; `new`: hozir tugagan o'yin bilan bajarilganlar.
    QuestReady {
        ready: usize,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        new: Vec<&'static str>,
    },
    League {
        game: GameKind,
        season: i32,
        ends_in_s: u64,
        leagues: Vec<LeagueInfo>,
        me: BoardRow,
        top: Vec<BoardRow>,
    },
    /// Tikishli o'yindan keyin reyting o'zgardi.
    Rating {
        change: RatingChange,
    },
    TaskDone {
        id: i64,
        reward: i64,
        balance: i64,
    },
    /// O'ynash uchun avval shu kanal yoki guruhlarga qo'shilish kerak.
    /// Keyin `not_member` xatosi keladi.
    /// `entry`: o'yin bosilmasdan so'raldi (kirishda, davriy tekshiruvda, `CheckJoin` javobida), xato kelmaydi.
    MustJoin {
        /// Avval botda START bosish kerak.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        start: bool,
        channels: Vec<Task>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        entry: bool,
        /// Telegram bu odamni guruhda botga ko'rsatmayapti: qo'shilgan bo'lsa bitta xabar yozsin.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        unseen: bool,
    },
    /// Hamma majburiy guruhda bor: qo'shilish oynasi yopiladi.
    JoinOk,
    Admin {
        role: Role,
        stats: Stats,
        admins: Vec<AdminRow>,
        channels: Vec<Channel>,
        /// AI bo'sh stolga necha soniyadan keyin kiradi (0: kirmaydi).
        ai_wait_s: u64,
        ai_yandex_wait_s: u64,
        /// Ilovada shuncha soniya o'ynamay turgan odamni AI chaqiradi.
        ai_idle_s: u64,
        ai_power: Power,
        /// Xabar yozadigan AI kalitlari (faqat egaga, kalitning oxirgi 4 belgisi bilan).
        ai_keys: Vec<crate::writer::AiKeyRow>,
        /// AI bugun yozgan matnlar soni va bittasi namuna uchun.
        ai_texts: usize,
        ai_sample: Option<String>,
        /// Hech kim stol ochmagan bo'lsa AI o'zi ochib turadi.
        ai_rooms: bool,
        /// AI o'yinchilarni o'z stoliga chaqiradi.
        ai_calls: bool,
        /// Bot odam ochgan stolni guruhga va ilovadagilarga aytadi.
        announce: bool,
        voice: VoiceMode,
    },
    Sources {
        sources: Vec<Source>,
    },
    Players {
        players: Vec<PlayerRow>,
    },
    /// Ega tanga berdi: kimga, qancha, uning yangi balansi.
    Gifted {
        player: i64,
        amount: i64,
        balance: i64,
    },
    Tours {
        tours: Vec<crate::tour::TourView>,
    },
    /// Turnir holati o'zgardi (qatnashchilarga o'zi keladi).
    Tour {
        tour: crate::tour::TourView,
    },
    /// Yozilgan turniringiz hozir boshlanadi.
    TourSoon {
        tour: String,
        name: String,
        in_s: i64,
    },
    /// Turnirdagi navbatdagi o'yiningiz tayyor.
    TourMatch {
        tour: String,
        name: String,
        round: usize,
        rounds: usize,
        code: String,
        opponent: String,
        join_in_s: u64,
    },
    /// Hamyon holati. `gift` — shu so'rovda berilgan kunlik sovg'a.
    Wallet {
        wallet: Wallet,
        #[serde(skip_serializing_if = "Option::is_none")]
        gift: Option<i64>,
    },
    /// Stolda balans o'zgardi (tikish muzlatildi, qaytdi yoki yutuq tushdi).
    Balance {
        balance: i64,
    },
    History {
        entries: Vec<LedgerEntry>,
    },
    Shop {
        items: Vec<crate::progress::ShopItem>,
        profile: crate::progress::Profile,
    },
    Profile {
        profile: crate::progress::Profile,
    },
    /// O'yin tugadi: tajriba qo'shildi (bo'lsa, yangi daraja mukofoti).
    Xp {
        gain: crate::progress::XpGain,
    },
    /// Stoldagi chat xabari.
    Chat {
        code: String,
        seat: usize,
        name: String,
        text: String,
    },
    /// Ovozli stolda kim suhbatda. `me`: mening raqamim (`peers` ichida o'zim ham bor).
    Voice {
        code: String,
        me: u64,
        peers: Vec<VoicePeer>,
    },
    /// Ulanish manzillari (vositachi bilan). Suhbatdoshlar ro'yxatidan oldin keladi.
    VoiceIce {
        servers: Vec<crate::relay::IceServer>,
    },
    VoiceSignal {
        code: String,
        from: u64,
        data: String,
    },
    /// Shikoyatlar sabab (yoki chat taqiqi) shuncha soniya gapira olmaysiz.
    VoiceBan {
        left_s: i64,
    },
    /// Shikoyat qabul qilindi.
    VoiceReported,
    State {
        table: TableView,
    },
    Tables {
        tables: Vec<TableSummary>,
        /// Hozir ilovada nechta odam bor.
        online: usize,
    },
    Error {
        #[serde(skip_serializing_if = "Option::is_none")]
        req: Option<u64>,
        code: ErrorCode,
        message: String,
    },
    Left {
        code: String,
    },
    Pong,
    /// Viloyatlar jangi. Jang yo'q bo'lsa `battle: null`.
    Battle {
        battle: Option<Box<crate::battle::BattleView>>,
    },
    /// Jang paytida yutdim. `counted`: viloyatimga ochko yozildi. `region` yo'q: hali viloyat
    /// tanlamaganman.
    BattleWin {
        #[serde(skip_serializing_if = "Option::is_none")]
        region: Option<String>,
        /// Mening ochkolarim, viloyatning o'rni va hamma ochkosi.
        wins: i32,
        place: usize,
        total: i64,
        counted: bool,
        /// Oldingi viloyatdan o'tish uchun kerak ochko (birinchi o'rinda yo'q).
        #[serde(skip_serializing_if = "Option::is_none")]
        ahead: Option<i64>,
    },
    /// Jang tugadi, viloyatim yutdi.
    BattlePrize {
        region: &'static str,
        reward: i64,
        /// Eng zo'r beshlikdan: maxsus karta orqasi ham berildi.
        top: bool,
        /// Sovg'a qilingan oltin a'zolik (kun).
        gold: i32,
        balance: i64,
    },
    /// `ShareInvite` javobi: tayyorlangan xabar raqami. `None` bo'lsa mijoz
    /// oddiy ulashish havolasiga qaytadi.
    ShareReady {
        id: Option<String>,
    },
}

/// Suhbatdagi ulanish: `id` ulanish raqami.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct VoicePeer {
    pub id: u64,
    pub seat: usize,
    pub mic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceWhat {
    Connected,
    Failed,
    /// Mikrofonga ruxsat berilmadi.
    Denied,
    /// Telefon yoki ilova qo'llamaydi.
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Auth,
    NotFound,
    Full,
    Started,
    NotSeated,
    Stale,
    Duplicate,
    Illegal,
    BadRequest,
    Limit,
    BotTable,
    NotFinished,
    Unavailable,
    /// Tanga yetmaydi.
    Funds,
    /// Faqat adminlar uchun.
    Forbidden,
    /// Kanal yoki guruhga obuna topilmadi.
    NotMember,
    /// Boshlangan o'yini bor: odam o'sha stolga qaytariladi.
    InGame,
    /// Stol hozircha faqat ochilgan guruhining a'zolariga.
    GroupOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        ApiError { code, message: message.into() }
    }
    pub fn to_msg(&self, req: Option<u64>) -> ServerMsg {
        ServerMsg::Error { req, code: self.code, message: self.message.clone() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Waiting,
    Playing,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TourRef {
    pub id: String,
    pub round: usize,
    /// Raqib kelmasa texnik g'alabagacha qolgan vaqt.
    pub join_in_s: u64,
    pub walkover: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TableSummary {
    pub code: String,
    #[serde(flatten)]
    pub settings: TableSettings,
    pub stage: Stage,
    pub seated: usize,
    pub host: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Hozir ulangan odamlar. Hech kim ulanmagan stol ochiq ro'yxatda ko'rinmaydi.
    #[serde(skip)]
    pub present: usize,
    /// Stolda faqat AI kutyapti: `host` uning ismi.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ai: bool,
    /// AI o'zi ochgan stol.
    #[serde(skip)]
    pub hosted: bool,
    /// Raqiblari faqat AI: do'sti chaqirsa xalaqit bermaydi.
    #[serde(skip)]
    pub alone: bool,
    /// Stolda o'tirgan, ulangan odamlar (botlarsiz).
    #[serde(skip)]
    pub people: Vec<i64>,
    /// Hamma o'rinlar (faqat admin panel uchun).
    #[serde(skip)]
    pub who: Vec<Option<crate::insight::LiveSeat>>,
    #[serde(skip)]
    pub tour: bool,
    /// Guruhda `/oyna` bilan ochilgan stol.
    #[serde(skip)]
    pub group: Option<crate::grouptable::GroupView>,
    /// Stol yangi server nusxasiga topshirildi: bu nusxa u haqda endi hech narsa yozmaydi.
    #[serde(skip)]
    pub frozen: bool,
}

impl TableSummary {
    /// Onlayn zalda ko'rinadigan, bo'sh o'rni bor stol.
    pub fn open(&self) -> bool {
        self.settings.mode == TableMode::Public
            && self.stage == Stage::Waiting
            && self.seated < self.settings.players
            && self.present > 0
            && !self.private()
    }

    /// Hozircha faqat ochilgan guruhining a'zolariga.
    pub fn private(&self) -> bool {
        self.group.as_ref().is_some_and(|g| g.link.private())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeatView {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Oltin a'zo.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gold: bool,
    pub bot: bool,
    /// Bo'sh o'ringa o'tirgan aqlli raqib: ismi «AI» bilan tugaydi.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ai: bool,
    /// O'yinchi chiqib ketgan yoki uzoq javob bermagan: o'rnida bot yuryapti.
    pub autopilot: bool,
    pub connected: bool,
    pub ready: bool,
}

/// O'yinchiga yuboriladigan stol holati. Faqat shu o'yinchi ko'rishi
/// mumkin bo'lgan ma'lumot bor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TableView {
    pub code: String,
    #[serde(flatten)]
    pub settings: TableSettings,
    pub stage: Stage,
    pub rev: u64,
    pub seats: Vec<Option<SeatView>>,
    /// Ko'ruvchining o'rni.
    pub you: Option<usize>,
    /// Ko'ruvchining oxirgi qabul qilingan `req` raqami.
    pub your_req: u64,
    /// Kimning yurishi kutilmoqda (stol o'rinlari).
    pub pending: Vec<usize>,
    /// Navbatdagi yurish uchun qolgan vaqt, millisekund.
    pub deadline_ms: Option<u64>,
    /// Bura: kombinatsiya avtomatik yurilishigacha qolgan vaqt, millisekund
    /// (ogohlantirish shu vaqt tugashidan `combo_warn_ms` oldin ko'rsatiladi).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combo_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combo_warn_ms: Option<u64>,
    /// Onlayn stol to'ldi: o'yin shuncha millisekunddan keyin boshlanadi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_in_ms: Option<u64>,
    /// Hech kim kelmasa AI shuncha millisekunddan keyin o'tiradi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_in_ms: Option<u64>,
    /// AI bilan o'yin tikishsiz bo'ladi, boshlanganda tikish qaytadi.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub friendly: bool,
    /// Oxirgi o'yinning tanga natijasi, o'rin bo'yicha sof o'zgarish
    /// (yutuq minus tikish). Tikishsiz stolda va taqsimotgacha `null`.
    pub result: Option<Vec<Option<i64>>>,
    /// O'yin tugaguncha chiqib ketgan (o'rnida bot o'ynagan) o'rinlar: birinchi bo'lsa ham yutmaydi.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub quit: Vec<usize>,
    /// Turnir o'yini: turnir raqami, bosqich va kelish muddati (soniya).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tour: Option<TourRef>,
    /// O'yin holati. Sozlamadagi `game` (o'yin turi) bilan to'qnashmasligi
    /// uchun alohida nom: JSON'da bitta kalit ikki marta chiqmasin.
    pub play: Option<GameView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "game", rename_all = "snake_case")]
pub enum GameView {
    Bura(Box<BuraView>),
    Durak(Box<DurakTableView>),
}

/// Bura seriyasi. `deal` ichidagi barcha o'rin raqamlari stol o'rinlariga
/// aylantirilgan; seriyadan chiqqanlarning `hand_counts` qiymati 0.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BuraView {
    pub deal_no: u32,
    pub penalties: Vec<u32>,
    pub draw_debt: u32,
    /// Seriyadan chiqib ketgan o'rinlar.
    pub out: Vec<bool>,
    pub deal: DealView,
    /// Oxirgi tugagan tarqatish natijasi (keyingisi boshlanguncha ko'rsatiladi).
    pub last_deal: Option<DealResult>,
    /// Seriya tugagach yakuniy o'rinlar (stol o'rinlari bilan).
    pub standings: Option<Vec<Standing>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealResult {
    /// Stol o'rni bo'yicha olingan ochkolar; qatnashmaganlar `None`.
    pub points: Vec<Option<u32>>,
    pub penalties_added: Vec<u32>,
    pub last_trick_winner: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DurakTableView {
    pub view: DurakView,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_messages_parse() {
        let m: ClientMsg = serde_json::from_str(r#"{"type":"create_table","game":"bura","mode":"bot"}"#).unwrap();
        assert_eq!(
            m,
            ClientMsg::CreateTable {
                settings: TableSettings {
                    game: GameKind::Bura,
                    players: 2,
                    mode: TableMode::Bot,
                    penalty_limit: 12,
                    closed_discards: false,
                    passing: false,
                    teams: false,
                    stake: 0,
                    voice: false
                }
            }
        );
        let m: ClientMsg = serde_json::from_str(
            r#"{"type":"action","code":"AB12CD","rev":4,"req":9,"move":{"game":"durak","action":{"beat":{"attack":"8H","with":"10H"}}}}"#,
        )
        .unwrap();
        assert!(matches!(m, ClientMsg::Action { rev: 4, req: 9, mv: GameMove::Durak { .. }, .. }));
        let m: ClientMsg = serde_json::from_str(
            r#"{"type":"action","code":"X","rev":1,"req":1,"move":{"game":"durak","action":"take"}}"#,
        )
        .unwrap();
        assert!(matches!(m, ClientMsg::Action { mv: GameMove::Durak { action: DurakAction::Take }, .. }));
        let m: ClientMsg = serde_json::from_str(
            r#"{"type":"action","code":"X","rev":1,"req":1,"move":{"game":"bura","cards":["AS","10S"]}}"#,
        )
        .unwrap();
        assert!(matches!(m, ClientMsg::Action { mv: GameMove::Bura { .. }, .. }));
        assert!(serde_json::from_str::<ClientMsg>(r#"{"type":"nuke"}"#).is_err());
    }

    #[test]
    fn server_messages_serialize() {
        let e = ApiError::new(ErrorCode::NotFound, "yo'q").to_msg(Some(3));
        assert_eq!(
            serde_json::to_string(&e).unwrap(),
            r#"{"type":"error","req":3,"code":"not_found","message":"yo'q"}"#
        );
        assert_eq!(serde_json::to_string(&ServerMsg::Pong).unwrap(), r#"{"type":"pong"}"#);
    }
}

impl ServerMsg {
    pub fn must_join(m: crate::gate::Missing, entry: bool) -> ServerMsg {
        ServerMsg::MustJoin { start: m.start, channels: m.channels, entry, unseen: m.unseen }
    }
}
