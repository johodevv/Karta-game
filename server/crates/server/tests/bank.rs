//! Tanga daftari: bonuslar, tikishni muzlatish, bank taqsimoti va
//! qaytarish. Bir xil ssenariylar xotira daftarida va (agar
//! `TEST_DATABASE_URL` berilgan bo'lsa) haqiqiy PostgreSQL'da tekshiriladi.

mod common;

use kartaxona_server::admin::AiSettings;
use kartaxona_server::auth::PlayerInfo;
use kartaxona_server::bank::{Ai, Bank, BankError, Pot, HOUSE, WELCOME_BONUS};
use kartaxona_server::progress::{level_reward, CALENDAR, CALENDAR_ITEM};
use kartaxona_server::writer::Writer;

const DAY: u64 = 86_400;
const NOW: u64 = 20_000 * DAY + 3_600;

/// Har bir ishga tushirishda yangi o'yinchi raqamlari: PostgreSQL'dagi
/// eski yozuvlar bilan to'qnashmaydi.
struct Ids(i64);

impl Ids {
    fn new() -> Ids {
        Ids(i64::from(rand::random::<u32>()) * 1_000 + 1_000_000_000_000)
    }
    fn player(&mut self) -> PlayerInfo {
        self.0 += 1;
        PlayerInfo::new(self.0, format!("p{}", self.0))
    }
}

fn pot(tag: &str, round: u32) -> Pot {
    Pot { table_uid: format!("{tag}-{:016x}", rand::random::<u64>()), round, code: "TEST22".into() }
}

async fn fresh(bank: &Bank, ids: &mut Ids) -> i64 {
    let p = ids.player();
    let w = bank.ensure_player(&p, Some("uz"), NOW).await.unwrap();
    assert_eq!(w.balance, WELCOME_BONUS);
    p.id
}

async fn balance(bank: &Bank, id: i64) -> i64 {
    bank.wallet(id, NOW).await.unwrap().balance
}

async fn scenarios(bank: Bank) {
    let mut ids = Ids::new();

    // Kirish bonusi faqat bir marta.
    let p = ids.player();
    assert_eq!(bank.ensure_player(&p, None, NOW).await.unwrap().balance, WELCOME_BONUS);
    assert_eq!(bank.coins(p.id).await.unwrap(), Some(WELCOME_BONUS));
    assert_eq!(bank.coins(-987_654_321_000).await.unwrap(), None, "hali kirmagan odam");
    assert_eq!(bank.ensure_player(&p, Some("ru"), NOW + 5).await.unwrap().balance, WELCOME_BONUS);
    let h = bank.history(p.id, 10).await.unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].kind.as_str(), h[0].amount, h[0].balance), ("welcome", WELCOME_BONUS, Some(WELCOME_BONUS)));

    // Kunlik sovg'a: 30 kunlik kalendar, kuniga bir marta, UTC bo'yicha.
    let (d1, d2) = (CALENDAR[0], CALENDAR[1]);
    let (w, gift) = bank.claim_daily(p.id, NOW).await.unwrap();
    assert_eq!((gift, w.balance, w.daily_ready, w.daily_day), (Some(d1), WELCOME_BONUS + d1, false, 2));
    let (w, gift) = bank.claim_daily(p.id, NOW + 600).await.unwrap();
    assert_eq!((gift, w.balance), (None, WELCOME_BONUS + d1));
    assert!(w.daily_in_s > 0 && w.daily_in_s <= DAY);
    // Kun o'tkazib yuborilsa hisob to'xtab turadi: 3 kundan keyin ham 2-kun.
    let (w, gift) = bank.claim_daily(p.id, NOW + 3 * DAY).await.unwrap();
    assert_eq!((gift, w.balance, w.daily_day), (Some(d2), WELCOME_BONUS + d1 + d2, 3));

    // Kalendarning 30-kuni: katta mukofot va sotilmaydigan karta orqasi, keyin 1-kundan.
    let c = fresh(&bank, &mut ids).await;
    let mut total = 0;
    for d in 0..30 {
        let (_, gift) = bank.claim_daily(c, NOW + d * DAY).await.unwrap();
        total += gift.unwrap();
    }
    assert_eq!(total, CALENDAR.iter().sum::<i64>());
    assert!(bank.shop(c).await.unwrap().iter().any(|i| i.id == CALENDAR_ITEM && i.owned));
    assert_eq!(bank.wallet(c, NOW + 30 * DAY).await.unwrap().daily_day, 1);

    // Do'kon: sotib olish bir marta yechiladi, tekin va sotilmaydigan bezak sotilmaydi.
    let s = fresh(&bank, &mut ids).await;
    assert_eq!(bank.buy(s, "back:kok-girih").await.unwrap(), WELCOME_BONUS - 3_000);
    assert_eq!(bank.buy(s, "back:kok-girih").await.unwrap(), WELCOME_BONUS - 3_000);
    assert_eq!(bank.buy(s, "table:firuza").await, Err(BankError::NotFound));
    assert_eq!(bank.buy(s, "back:tun").await, Err(BankError::NotFound));
    assert_eq!(bank.buy(s, "table:binafsha").await, Err(BankError::Funds));
    assert_eq!(bank.equip(s, "table:zumrad").await, Err(BankError::NotFound));
    let pr = bank.equip(s, "back:kok-girih").await.unwrap();
    assert_eq!((pr.table.as_str(), pr.back.as_str()), ("table:firuza", "back:kok-girih"));
    assert_eq!(balance(&bank, s).await, WELCOME_BONUS - 3_000);

    // Tajriba: 100 da 2-daraja va tanga mukofoti, bir marta.
    let x = fresh(&bank, &mut ids).await;
    let g = bank.add_xp(x, 60).await.unwrap();
    assert_eq!((g.profile.level, g.level_up), (1, None));
    let g = bank.add_xp(x, 60).await.unwrap();
    assert_eq!(
        (g.profile.level, g.level_up, g.balance),
        (2, Some(level_reward(2)), Some(WELCOME_BONUS + level_reward(2)))
    );
    assert_eq!((g.profile.xp, g.profile.level_xp, g.profile.next_xp), (120, 100, 300));
    let g = bank.add_xp(x, 10).await.unwrap();
    assert_eq!(g.level_up, None);

    // Muzlatish takrorlansa ikki marta yechilmaydi; qaytarish ham bir marta.
    let a = fresh(&bank, &mut ids).await;
    let p1 = pot("hold", 1);
    assert_eq!(bank.hold(&p1, a, 1_000).await.unwrap(), 4_000);
    assert_eq!(bank.hold(&p1, a, 1_000).await.unwrap(), 4_000);
    assert_eq!(bank.release(&p1, a).await.unwrap(), Some(5_000));
    assert_eq!(bank.release(&p1, a).await.unwrap(), None);
    assert_eq!(balance(&bank, a).await, 5_000);
    // Qaytarilgandan keyin shu o'yinga yana o'tirsa yana yechiladi.
    assert_eq!(bank.hold(&p1, a, 1_000).await.unwrap(), 4_000);
    assert_eq!(bank.release(&p1, a).await.unwrap(), Some(5_000));

    // Tanga yetmasa hech narsa o'zgarmaydi.
    let p2 = pot("funds", 1);
    assert_eq!(bank.hold(&p2, a, 10_000).await, Err(BankError::Funds));
    assert_eq!(balance(&bank, a).await, 5_000);
    assert_eq!(bank.release(&p2, a).await.unwrap(), None);
    // Hamyoni ochilmagan o'yinchi tikish qila olmaydi.
    let ghost = ids.player();
    assert!(bank.hold(&p2, ghost.id, 100).await.is_err());

    // Bitta g'olib: 2000 dan 5% komissiya.
    let b = fresh(&bank, &mut ids).await;
    let p3 = pot("win", 1);
    bank.hold(&p3, a, 1_000).await.unwrap();
    bank.hold(&p3, b, 1_000).await.unwrap();
    let pay = bank.settle(&p3, &[a]).await.unwrap();
    assert_eq!(pay.commission, 100);
    let mut deltas = pay.deltas.clone();
    deltas.sort();
    let mut want = vec![(a, 900), (b, -1_000)];
    want.sort();
    assert_eq!(deltas, want);
    assert_eq!(pay.balances, vec![(a, 5_900)]);
    assert_eq!((balance(&bank, a).await, balance(&bank, b).await), (5_900, 4_000));
    // Ikkinchi taqsimot hech narsa qilmaydi.
    let again = bank.settle(&p3, &[a]).await.unwrap();
    assert!(again.balances.is_empty() && again.commission == 0);
    assert_eq!((balance(&bank, a).await, balance(&bank, b).await), (5_900, 4_000));
    // O'yindan keyin chiqib ketsa ham taqsimlangan tikish qaytmaydi.
    assert_eq!(bank.release(&p3, b).await.unwrap(), None);
    assert_eq!(bank.refund_table(&p3.table_uid).await.unwrap(), vec![]);

    // Durang (g'olib yo'q): hamma tikishi qaytadi, komissiya yo'q.
    let p4 = pot("draw", 1);
    bank.hold(&p4, a, 500).await.unwrap();
    bank.hold(&p4, b, 500).await.unwrap();
    let pay = bank.settle(&p4, &[]).await.unwrap();
    assert_eq!(pay.commission, 0);
    assert!(pay.deltas.iter().all(|d| d.1 == 0));
    assert_eq!((balance(&bank, a).await, balance(&bank, b).await), (5_900, 4_000));

    // G'olib tikmagan bo'lsa ham durang kabi.
    let c = fresh(&bank, &mut ids).await;
    let p5 = pot("outsider", 1);
    bank.hold(&p5, a, 100).await.unwrap();
    let pay = bank.settle(&p5, &[c]).await.unwrap();
    assert_eq!(pay.commission, 0);
    assert_eq!(balance(&bank, a).await, 5_900);

    // Uch kishi, ikki g'olib: 300 → 142 + 142, qoldiq 16 komissiyaga.
    let p6 = pot("split", 1);
    for id in [a, b, c] {
        bank.hold(&p6, id, 100).await.unwrap();
    }
    let pay = bank.settle(&p6, &[a, c]).await.unwrap();
    assert_eq!(pay.commission, 16);
    assert_eq!(balance(&bank, a).await, 5_900 + 42);
    assert_eq!(balance(&bank, b).await, 4_000 - 100);
    assert_eq!(balance(&bank, c).await, 5_000 + 42);

    // O'rinli taqsimot (Bura 3 kishi): 300 → 5% = 15, 285 ni 60/40: 171 va 114.
    let (d, e, f) = (fresh(&bank, &mut ids).await, fresh(&bank, &mut ids).await, fresh(&bank, &mut ids).await);
    let p6b = pot("places", 1);
    for id in [d, e, f] {
        bank.hold(&p6b, id, 100).await.unwrap();
    }
    let pay = bank.settle_weighted(&p6b, &[(f, 60), (d, 40)]).await.unwrap();
    assert_eq!(pay.commission, 15);
    let mut deltas = pay.deltas.clone();
    deltas.sort();
    let mut want = vec![(f, 71), (d, 14), (e, -100)];
    want.sort();
    assert_eq!(deltas, want);
    assert_eq!(
        (balance(&bank, f).await, balance(&bank, d).await, balance(&bank, e).await),
        (5_071, 5_014, 4_900),
        "1-o'rin +71, 2-o'rin +14, yutqazgan -100"
    );
    assert!(bank.settle_weighted(&p6b, &[(f, 60), (d, 40)]).await.unwrap().balances.is_empty(), "bir marta");

    // Har o'yin alohida: keyingi o'yinning tikishi oldingisiga aralashmaydi.
    let uid = format!("rounds-{:016x}", rand::random::<u64>());
    let r1 = Pot { table_uid: uid.clone(), round: 1, code: "TEST22".into() };
    let r2 = Pot { round: 2, ..r1.clone() };
    bank.hold(&r1, a, 100).await.unwrap();
    bank.hold(&r1, b, 100).await.unwrap();
    bank.hold(&r2, a, 100).await.unwrap();
    bank.settle(&r1, &[b]).await.unwrap();
    assert_eq!(balance(&bank, b).await, 3_900 - 100 + 190);
    // Stol yopildi: faqat ikkinchi o'yinning tikishi qaytadi.
    let back = bank.refund_table(&uid).await.unwrap();
    assert_eq!(back, vec![(a, 5_942 - 100)]);

    // Server o'chmoqda: o'z tikishlarini qaytaradi va yangisini qabul qilmaydi.
    let p7 = pot("own", 1);
    bank.hold(&p7, c, 1_000).await.unwrap();
    let own = bank.refund_own().await.unwrap();
    assert!(own.contains(&(c, 5_042)));
    bank.close();
    assert!(matches!(bank.hold(&p7, c, 100).await, Err(BankError::Unavailable(_))));
    // Taqsimot va qaytarish yopilgandan keyin ham ishlaydi (hech narsa qolmagan).
    assert_eq!(bank.settle(&p7, &[c]).await.unwrap().commission, 0);
    assert_eq!(balance(&bank, c).await, 5_042);

    // Tarix: yangisi birinchi.
    let h = bank.history(a, 50).await.unwrap();
    assert_eq!(h[0].kind, "refund");
    assert!(h.iter().any(|e| e.kind == "win" && e.amount == 1_900));
    assert!(h.iter().any(|e| e.kind == "stake" && e.amount == -1_000));

    // O'yin statistikasi.
    let before = bank.stats().await.unwrap();
    let g = kartaxona_server::admin::GameRecord {
        code: "TEST22".into(),
        game: "bura".into(),
        mode: "friends".into(),
        stake: 100,
        players: 2,
        humans: 2,
        commission: 10,
        ai: 0,
        ai_profit: 0,
        who: "Ali, Vali".into(),
        won: "Ali".into(),
    };
    bank.record_game(&g).await.unwrap();
    let after = bank.stats().await.unwrap();
    assert_eq!(after.games_total, before.games_total + 1);
    assert_eq!(after.stake_games_24h, before.stake_games_24h + 1);
    assert!(after.players >= 4 && after.active_24h >= 1);

    // Hech bir tanga yo'qolmaydi va o'z-o'zidan paydo bo'lmaydi.
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Bir vaqtdagi so'rovlar: bitta bank faqat bir marta taqsimlanadi,
/// bitta tikish faqat bir marta yechiladi.
async fn races(bank: Bank) {
    let mut ids = Ids::new();
    let a = fresh(&bank, &mut ids).await;
    let b = fresh(&bank, &mut ids).await;
    let p = pot("race", 1);
    let holds: Vec<_> = (0..8)
        .map(|_| {
            let (bank, p) = (bank.clone(), p.clone());
            tokio::spawn(async move { bank.hold(&p, a, 1_000).await })
        })
        .collect();
    for h in holds {
        assert_eq!(h.await.unwrap().unwrap(), 4_000);
    }
    bank.hold(&p, b, 1_000).await.unwrap();
    let settles: Vec<_> = (0..8)
        .map(|_| {
            let (bank, p) = (bank.clone(), p.clone());
            tokio::spawn(async move { bank.settle(&p, &[b]).await })
        })
        .collect();
    let mut paid = 0;
    for s in settles {
        paid += s.await.unwrap().unwrap().balances.len();
    }
    assert_eq!(paid, 1);
    assert_eq!((balance(&bank, a).await, balance(&bank, b).await), (4_000, 5_900));
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn memory_ledger() {
    scenarios(Bank::memory()).await;
    races(Bank::memory()).await;
}

fn pg_url() -> Option<String> {
    let url = std::env::var("TEST_DATABASE_URL").ok().filter(|u| !u.is_empty());
    if url.is_none() {
        eprintln!("TEST_DATABASE_URL yo'q: PostgreSQL sinovi o'tkazib yuborildi");
    }
    url
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_ledger() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    // Migratsiya qayta ishga tushsa ham xato bermaydi.
    Bank::migrate(&url).await.unwrap();
    // Oldingi versiyaga qaytarilgan server bazada o'zi bilmaydigan migratsiyani ko'radi: bu ham xato emas.
    let db = sqlx::PgPool::connect(&url).await.unwrap();
    let future = "insert into _sqlx_migrations (version, description, success, checksum, execution_time) \
                  values (99990101000000, 'kelajak', true, '\\x00', 0) on conflict do nothing";
    sqlx::query(future).execute(&db).await.unwrap();
    let rolled_back = Bank::migrate(&url).await;
    sqlx::query("delete from _sqlx_migrations where version = 99990101000000").execute(&db).await.unwrap();
    rolled_back.unwrap();
    scenarios(Bank::postgres(&url).unwrap()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_races() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    races(Bank::postgres(&url).unwrap()).await;
}

/// Adminlar, qidiruv va obuna vazifalari.
async fn admin_flow(bank: Bank) {
    use kartaxona_server::admin::NewChannel;
    let mut ids = Ids::new();
    let owner = ids.player();
    let p = ids.player();
    let uname = format!("tester_{}", p.id);
    bank.ensure_profile(&owner, None, None, NOW).await.unwrap();
    bank.ensure_profile(&p, Some("uz"), Some(&uname), NOW).await.unwrap();

    let found = bank.find_players(&format!("@{uname}")).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].id, found[0].username.as_deref()), (p.id, Some(uname.as_str())));
    assert_eq!(bank.find_players(&p.id.to_string()).await.unwrap()[0].id, p.id);
    assert!(bank.find_players("x").await.unwrap().is_empty(), "juda qisqa so'rov");

    assert!(!bank.is_admin(p.id).await.unwrap());
    assert_eq!(bank.add_admin(ids.player().id, owner.id).await, Err(BankError::NotFound));
    bank.add_admin(p.id, owner.id).await.unwrap();
    bank.add_admin(p.id, owner.id).await.unwrap();
    assert!(bank.is_admin(p.id).await.unwrap());
    let admins = bank.admins(&[owner.id]).await.unwrap();
    let mine: Vec<_> = admins.iter().filter(|a| a.id == owner.id || a.id == p.id).collect();
    assert_eq!(mine.len(), 2);
    assert!(mine.iter().any(|a| a.id == owner.id && a.owner && a.name == owner.name));
    bank.remove_admin(p.id).await.unwrap();
    assert!(!bank.is_admin(p.id).await.unwrap());

    let chat_id = -1_000_000_000_000 - i64::from(rand::random::<u32>());
    let new = NewChannel {
        chat_id,
        kind: "channel".into(),
        title: "Kanal".into(),
        username: Some("kanal".into()),
        link: "https://t.me/kanal".into(),
        reward: 1_000,
    };
    let ch = bank.add_channel(&new, owner.id).await.unwrap();
    assert_eq!((ch.reward, ch.active, ch.claimed), (1_000, true, 0));
    // Qayta qo'shish yangilaydi, yangi qator ochmaydi.
    let again = bank.add_channel(&NewChannel { title: "Kanal 2".into(), ..new.clone() }, owner.id).await.unwrap();
    assert_eq!((again.id, again.title.as_str()), (ch.id, "Kanal 2"));

    let tasks = bank.tasks(p.id).await.unwrap();
    assert!(tasks.iter().any(|t| t.id == ch.id && !t.done));
    assert_eq!(bank.claim_task(&ch, p.id).await.unwrap(), Some(6_000));
    assert_eq!(bank.claim_task(&ch, p.id).await.unwrap(), None);
    assert!(bank.tasks(p.id).await.unwrap().iter().any(|t| t.id == ch.id && t.done));
    assert_eq!(bank.channel(ch.id).await.unwrap().unwrap().claimed, 1);

    // Majburiy: yoqilgan va belgilanganlar ro'yxatda; `None` belgini o'zgartirmaydi.
    assert!(bank.required_channels().await.unwrap().is_empty());
    bank.set_channel(ch.id, true, 1_000, Some(true)).await.unwrap();
    assert_eq!(bank.required_channels().await.unwrap().iter().map(|c| c.id).collect::<Vec<_>>(), vec![ch.id]);
    bank.set_channel(ch.id, true, 1_000, None).await.unwrap();
    assert!(bank.channel(ch.id).await.unwrap().unwrap().required);

    bank.set_channel(ch.id, false, 500, None).await.unwrap();
    assert!(bank.required_channels().await.unwrap().is_empty(), "o'chirilgan kanal majburiy emas");
    let other = ids.player();
    bank.ensure_player(&other, None, NOW).await.unwrap();
    assert!(!bank.tasks(other.id).await.unwrap().iter().any(|t| t.id == ch.id), "o'chirilgani ko'rinmaydi");
    assert!(bank.tasks(p.id).await.unwrap().iter().any(|t| t.id == ch.id), "bajarilgani tarixda qoladi");
    assert_eq!(bank.set_channel(-5, true, 1, None).await, Err(BankError::NotFound));

    // Instagram sahifasi: yagona qator, qayta saqlansa nomi yangilanadi, raqami o'zgarmaydi.
    let page = bank.add_channel(&NewChannel::instagram("@eski_nom", 0).unwrap(), owner.id).await.unwrap();
    // Tangasiz tugma hech narsa yozmaydi: tanga qo'shilganda ochgan odam ham oladi.
    assert_eq!(bank.claim_task(&page, p.id).await.unwrap(), None);
    let new = NewChannel::instagram("https://www.instagram.com/KartaXona_bot?igsh=x", 700).unwrap();
    let page = bank.add_channel(&new, owner.id).await.unwrap();
    assert_eq!((page.kind.as_str(), page.username.as_deref()), ("instagram", Some("kartaxona_bot")));
    assert_eq!((page.link.as_str(), page.reward), ("https://www.instagram.com/kartaxona_bot/", 700));
    assert_eq!(bank.channels().await.unwrap().iter().filter(|c| c.kind == "instagram").count(), 1);
    let insta = |list: Vec<kartaxona_server::admin::Task>| list.into_iter().find(|t| t.kind == "instagram");
    assert!(!insta(bank.tasks(p.id).await.unwrap()).unwrap().done);
    let tasks_before = bank.stats().await.unwrap().tasks_total;
    let had = balance(&bank, p.id).await;
    assert_eq!(bank.claim_task(&page, p.id).await.unwrap(), Some(had + 700));
    assert_eq!(bank.claim_task(&page, p.id).await.unwrap(), None, "faqat bir marta");
    assert_eq!(bank.history(p.id, 1).await.unwrap()[0].kind, "visit");
    assert_eq!(bank.stats().await.unwrap().tasks_total, tasks_before, "sahifani ochish obuna hisoblanmaydi");
    // Hech qachon majburiy bo'lmaydi; o'chirilsa ochganlarga ham ko'rinmaydi.
    bank.set_channel(page.id, true, 700, Some(true)).await.unwrap();
    assert!(!bank.channel(page.id).await.unwrap().unwrap().required);
    assert!(bank.required_channels().await.unwrap().is_empty());
    assert!(insta(bank.tasks(p.id).await.unwrap()).unwrap().done);
    bank.set_channel(page.id, false, 700, None).await.unwrap();
    assert!(insta(bank.tasks(p.id).await.unwrap()).is_none());

    // Telefon ekraniga belgi: mukofot bir marta va alohida turda (obunalar soniga qo'shilmaydi).
    let had = bank.wallet(other.id, NOW).await.unwrap().balance;
    assert!(!bank.icon_task(other.id).await.unwrap().done);
    assert_eq!(bank.claim_icon(other.id).await.unwrap(), Some(had + 1_000));
    assert_eq!(bank.claim_icon(other.id).await.unwrap(), None);
    let icon = bank.icon_task(other.id).await.unwrap();
    assert!(icon.done && icon.reward == 1_000);
    assert_eq!(bank.history(other.id, 1).await.unwrap()[0].kind, "icon");

    // Ega bergan tanga («gift») ham berilgan tangalar hisobida; kalit bir martalik.
    let before = bank.wallet(other.id, NOW).await.unwrap().balance;
    let key = format!("gift:test:{}", other.id);
    assert_eq!(bank.grant(&key, "gift", other.id, 777, None).await.unwrap(), Some(before + 777));
    assert_eq!(bank.grant(&key, "gift", other.id, 777, None).await.unwrap(), None);

    let s = bank.stats().await.unwrap();
    assert!(s.tasks_total >= 1 && s.minted_total >= 3 * WELCOME_BONUS + 1_000 + 777);
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn memory_admin() {
    admin_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_admin() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    admin_flow(Bank::postgres(&url).unwrap()).await;
}

/// Liga: reyting, juftlik chegarasi, jadval, mavsum mukofoti.
/// Reklama havolalari: kim qaysi kanaldan keldi, nechtasi yangi va nechtasi o'ynadi.
async fn source_flow(bank: Bank) {
    let mut ids = Ids::new();
    let (tag, by) = (ids.player().id, ids.player().id);
    let (one, two) = (format!("Birinchi {tag}"), format!("Ikkinchi {tag}"));
    // Shu sinovniki: (kirdi, yangi, o'ynadi).
    let nums = async |name: &str| {
        let list = bank.sources().await.unwrap();
        list.into_iter().find(|s| s.name == name).map(|s| (s.came, s.fresh, s.played))
    };
    let code = async |name: &str| bank.sources().await.unwrap().into_iter().find(|s| s.name == name).unwrap().code;

    bank.add_source(&one, by).await.unwrap();
    bank.add_source(&two, by).await.unwrap();
    bank.add_source(&one.to_uppercase(), by).await.unwrap();
    let list = bank.sources().await.unwrap();
    let mine: Vec<&str> = list.iter().map(|s| s.name.as_str()).filter(|n| n.contains(&tag.to_string())).collect();
    assert_eq!(mine, [two.as_str(), one.as_str()], "yangisi tepada, bir xil nom ikkinchi marta ochilmaydi");
    let (a, b) = (code(&one).await, code(&two).await);
    assert!(a.len() == 6 && a != b, "{a} {b}");
    assert_eq!(nums(&one).await, Some((0, 0, 0)));

    // O'yinni bilmagan odam: birinchi kelgan kanaliga yoziladi, qayta bosishi sanalmaydi.
    let fresh = ids.player();
    bank.source_visit(&a, fresh.id).await.unwrap();
    bank.source_visit(&a, fresh.id).await.unwrap();
    bank.source_visit(&b, fresh.id).await.unwrap();
    assert_eq!((nums(&one).await, nums(&two).await), (Some((1, 1, 0)), Some((1, 0, 0))));
    // Eski o'yinchi: kirdi, lekin yangi emas.
    let old = ids.player();
    bank.ensure_player(&old, None, NOW).await.unwrap();
    bank.game_stats(old.id, true, true, NOW).await.unwrap();
    bank.source_visit(&a, old.id).await.unwrap();
    assert_eq!(nums(&one).await, Some((2, 1, 0)));
    // Yangi odam ilovaga kirdi, keyin bitta o'yinni tugatdi.
    bank.ensure_player(&fresh, None, NOW).await.unwrap();
    bank.source_visit(&a, fresh.id).await.unwrap();
    assert_eq!(nums(&one).await, Some((2, 1, 0)), "kirgandan keyin ham yangi bo'lib qoladi");
    bank.game_stats(fresh.id, false, false, NOW).await.unwrap();
    assert_eq!((nums(&one).await, nums(&two).await), (Some((2, 1, 1)), Some((1, 0, 0))));

    // Noma'lum kod hech narsani buzmaydi. O'chirilgan havola ko'rinmaydi va hisoblanmaydi.
    bank.source_visit("ZZZZZZ", ids.player().id).await.unwrap();
    let gone = bank.sources().await.unwrap().into_iter().find(|s| s.name == one).unwrap().id;
    bank.remove_source(gone).await.unwrap();
    bank.remove_source(gone).await.unwrap();
    bank.source_visit(&a, ids.player().id).await.unwrap();
    assert_eq!((nums(&one).await, nums(&two).await), (None, Some((1, 0, 0))));
    // Shu nom bilan yana ochilsa yangi havola va noldan hisob.
    bank.add_source(&one, by).await.unwrap();
    assert_eq!(nums(&one).await, Some((0, 0, 0)));
    assert_ne!(code(&one).await, a);
}

/// Guruhda ko'ringanlar: ismi yangilanadi, chiqib ketgani o'chadi, guruhlar aralashmaydi.
async fn group_flow(bank: Bank) {
    let mut ids = Ids::new();
    let (a, b, played) = (ids.player().id, ids.player().id, ids.player());
    let (chat, other) = (-a, -b);
    bank.ensure_player(&played, None, NOW).await.unwrap();
    bank.group_seen(chat, a, "Ali").await.unwrap();
    bank.group_seen(chat, a, "Ali aka").await.unwrap();
    bank.group_seen(chat, b, "Vali").await.unwrap();
    bank.group_seen(chat, played.id, "Gani").await.unwrap();
    bank.group_seen(other, b, "Vali").await.unwrap();
    bank.group_left(chat, b).await.unwrap();
    bank.group_left(chat, b).await.unwrap();
    let named = async |chat| {
        let all = bank.group_candidates(chat, 100_000).await.unwrap();
        all.into_iter().filter_map(|(id, n)| Some((id, n?))).collect::<Vec<_>>()
    };
    assert_eq!(named(chat).await, [(a, "Ali aka".to_string()), (played.id, "Gani".to_string())]);
    assert_eq!(named(other).await, [(b, "Vali".to_string())]);
    let all = bank.group_candidates(other, 100_000).await.unwrap();
    assert_eq!(all.get(&played.id), Some(&None), "o'yinchining shu guruhda ekani hali noma'lum");
}

#[tokio::test]
async fn memory_group_members() {
    group_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_group_members() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    group_flow(Bank::postgres(&url).unwrap()).await;
}

#[tokio::test]
async fn memory_sources() {
    source_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_sources() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    source_flow(Bank::postgres(&url).unwrap()).await;
}

async fn league_flow(bank: Bank) {
    use kartaxona_server::league::{League, SEASON_EPOCH, SEASON_SECS};
    let mut ids = Ids::new();
    // Har ishga tushishda boshqa mavsum: PostgreSQL'dagi eski ma'lumotga tegmaydi.
    let k = 1_000 + u64::from(rand::random::<u32>() % 1_000_000);
    let now = SEASON_EPOCH + k * SEASON_SECS + 3_600;
    let season = k as i32 + 1;
    let mut p = Vec::new();
    for _ in 0..4 {
        p.push(fresh(&bank, &mut ids).await);
    }
    let (a, b, c, d) = (p[0], p[1], p[2], p[3]);

    let ch = bank.rate_game("bura", &[a], &[b], now).await.unwrap();
    let by = |id: i64| ch.iter().find(|c| c.player == id).map(|c| (c.old, c.new));
    assert_eq!((by(a), by(b)), (Some((1000, 1016)), Some((1000, 984))));
    // Bir juftlik kuniga 5 tadan ortiq hisoblanmaydi.
    for _ in 0..6 {
        bank.rate_game("bura", &[a], &[b], now).await.unwrap();
    }
    let ra = bank.my_rating(a, "bura", season).await.unwrap();
    assert_eq!((ra.games, ra.wins, ra.rank), (5, 5, 1), "faqat 5 tasi hisoblandi");
    let frozen = ra.rating;
    assert_eq!(
        bank.rate_game("bura", &[a], &[b], now).await.unwrap().len(),
        0,
        "6-o'yindan keyin juftlik hisoblanmaydi"
    );
    assert_eq!(bank.my_rating(a, "bura", season).await.unwrap().rating, frozen);
    // Ertasiga yana hisoblanadi.
    assert_eq!(bank.rate_game("bura", &[a], &[b], now + 86_400).await.unwrap().len(), 2);

    // Ko'p kishilik o'yin: bir yutqazgan, uch g'olib.
    bank.rate_game("durak", &[a, b, c], &[d], now).await.unwrap();
    let rd = bank.my_rating(d, "durak", season).await.unwrap();
    assert_eq!((rd.rating, rd.games, rd.rank), (984, 1, 4));
    // Tikmagan yoki durang: hech narsa.
    assert!(bank.rate_game("durak", &[], &[a, b], now).await.unwrap().is_empty());
    assert!(bank.rate_game("chess", &[a], &[b], now).await.unwrap().is_empty());

    let top = bank.leaderboard("bura", season, 10).await.unwrap();
    assert_eq!(top.iter().map(|r| r.id).collect::<Vec<_>>(), vec![a, b]);
    assert!(top[0].rating > 1050);
    assert!(matches!(top[0].league, League::Bronze | League::Silver));
    // O'ynamagan: o'rin yo'q, boshlang'ich reyting.
    let rc = bank.my_rating(c, "bura", season).await.unwrap();
    assert_eq!((rc.rank, rc.rating, rc.games), (0, 1000, 0));

    // Mavsum tugadi: kamida 5 o'yinli birinchi o'rin mukofot oladi.
    let before = balance(&bank, a).await;
    let rewards = bank.close_seasons(now + SEASON_SECS).await.unwrap();
    let mine: Vec<_> = rewards.iter().filter(|r| r.0 == a || r.0 == b).cloned().collect();
    assert_eq!(mine.len(), 2, "{mine:?}");
    let got_a = mine.iter().find(|r| r.0 == a).unwrap().2;
    assert!(got_a >= 10_000, "1-o'rin bonusi");
    assert_eq!(balance(&bank, a).await, before + got_a);
    assert!(bank.close_seasons(now + SEASON_SECS).await.unwrap().iter().all(|r| r.0 != a), "ikkinchi marta yo'q");
    // Yangi mavsum: reyting yarim yo'l 1000 ga qaytadi.
    let last = bank.my_rating(a, "bura", season).await.unwrap().rating;
    let next = bank.my_rating(a, "bura", season + 1).await.unwrap();
    assert_eq!((next.rating, next.rank), (1000 + (last - 1000) / 2, 0));
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn memory_league() {
    league_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_league() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    league_flow(Bank::postgres(&url).unwrap()).await;
}

async fn tour_flow(bank: Bank) {
    use kartaxona_server::protocol::GameKind;
    use kartaxona_server::tour::{Entrant, Tour, TourStatus};
    let mut ids = Ids::new();
    let a = fresh(&bank, &mut ids).await;
    let b = fresh(&bank, &mut ids).await;
    let uid = format!("tour:T{:015x}", rand::random::<u64>() >> 4);
    let tp = Pot { table_uid: uid.clone(), round: 0, code: "TOURTEST".into() };
    let table = pot("t", 1);
    bank.hold(&tp, a, 1_000).await.unwrap();
    bank.hold(&tp, b, 1_000).await.unwrap();
    bank.hold(&table, a, 100).await.unwrap();

    // Server o'chganda oddiy tikish qaytadi, turnir badali esa turnir bilan qoladi.
    bank.refund_own().await.unwrap();
    assert_eq!(balance(&bank, a).await, WELCOME_BONUS - 1_000);
    assert_eq!(balance(&bank, b).await, WELCOME_BONUS - 1_000);

    // Taqsimot bankdan oshmaydi; qolgani komissiya. Takror chaqiruv hech narsa qilmaydi.
    assert!(bank.settle_split(&tp, &[(a, 2_500)]).await.is_err());
    let out = bank.settle_split(&tp, &[(a, 1_330), (b, 570)]).await.unwrap();
    assert_eq!(out, vec![(a, WELCOME_BONUS + 330), (b, WELCOME_BONUS - 430)]);
    assert!(bank.settle_split(&tp, &[(a, 1_330), (b, 570)]).await.unwrap().is_empty());
    assert_eq!(balance(&bank, a).await, WELCOME_BONUS + 330);

    // Sovrin bir marta.
    let key = format!("prize:{uid}");
    assert_eq!(bank.grant(&key, "prize", a, 700, Some("TOURTEST")).await.unwrap(), Some(WELCOME_BONUS + 1_030));
    assert_eq!(bank.grant(&key, "prize", a, 700, Some("TOURTEST")).await.unwrap(), None);

    // Turnir holati saqlanadi va o'qiladi.
    let t = Tour {
        id: uid[5..].to_string(),
        name: "Sinov".into(),
        game: GameKind::Durak,
        size: 4,
        fee: 1_000,
        bonus: 0,
        official: true,
        creator: a,
        creator_name: "p".into(),
        created_at: 1,
        starts_at: 2,
        status: TourStatus::Running,
        players: vec![Entrant { id: a, name: "A".into(), photo: None, lang: Some("uz".into()) }],
        rounds: Vec::new(),
        champion: None,
        payouts: Vec::new(),
        finished_at: None,
        reminded: false,
        called: false,
        cried: Some(300),
        post: Some((-100, 7)),
    };
    bank.save_tour(&t).await.unwrap();
    let mut t2 = t.clone();
    t2.status = TourStatus::Registering;
    bank.save_tour(&t2).await.unwrap();
    let loaded = bank.load_tours().await.unwrap();
    let got = loaded.iter().find(|x| x.id == t.id).expect("saqlangan turnir");
    assert_eq!(got.status, TourStatus::Registering);
    assert_eq!(got.players[0].lang.as_deref(), Some("uz"), "til saqlanadi");
}

#[tokio::test]
async fn memory_tour() {
    tour_flow(Bank::memory()).await;
}

#[tokio::test]
async fn postgres_tour() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    tour_flow(Bank::postgres(&url).unwrap()).await;
}

/// Kundalik vazifalar: o'yinlar sanaladi, mukofot kuniga bir marta, ertasi kun yangidan.
async fn quest_flow(bank: Bank) {
    use kartaxona_server::quests::GameDone;
    let mut ids = Ids::new();
    let p = fresh(&bank, &mut ids).await;
    let reward = |id: &str, list: &[kartaxona_server::quests::Quest]| list.iter().find(|q| q.id == id).unwrap().clone();

    // Hali hech narsa bajarilmagan: olib bo'lmaydi.
    assert_eq!(bank.claim_quest(p, "play3", NOW).await.unwrap(), None);
    assert!(matches!(bank.claim_quest(p, "yo'q", NOW).await, Err(BankError::NotFound)));

    let bot_win = GameDone { bura: true, won: true, online: false };
    let lose = GameDone { bura: false, won: false, online: true };
    assert_eq!(bank.quest_game(p, bot_win, NOW).await.unwrap(), vec!["bura1"]);
    assert!(bank.quest_game(p, lose, NOW).await.unwrap().contains(&"online1"));
    assert_eq!(bank.quest_game(p, bot_win, NOW).await.unwrap(), vec!["play3"]);
    let (list, reset) = bank.quests(p, NOW).await.unwrap();
    assert!(reset > 0 && reset <= DAY);
    let q = reward("play3", &list);
    assert_eq!((q.progress, q.goal, q.claimed), (3, 3, false));
    assert_eq!(reward("win3", &list).progress, 2);
    assert_eq!(reward("all", &list).progress, 3);
    assert_eq!(bank.quests_ready(p, NOW).await.unwrap(), 3);

    let before = balance(&bank, p).await;
    let (got, b) = bank.claim_quest(p, "play3", NOW).await.unwrap().expect("mukofot");
    assert_eq!(b, before + got);
    assert_eq!(bank.claim_quest(p, "play3", NOW + 60).await.unwrap(), None, "ikkinchi marta yo'q");
    assert!(reward("play3", &bank.quests(p, NOW).await.unwrap().0).claimed);
    assert_eq!(bank.quests_ready(p, NOW).await.unwrap(), 2);

    // Ertasi kun: hisob noldan.
    let (list, _) = bank.quests(p, NOW + DAY).await.unwrap();
    assert!(list.iter().all(|q| q.progress == 0 && !q.claimed));
    assert_eq!(bank.claim_quest(p, "bura1", NOW + DAY).await.unwrap(), None);
    // Kecha bajarilgani bugun olinmaydi, lekin kechagi kunda hali olsa bo'ladi.
    assert!(bank.claim_quest(p, "bura1", NOW).await.unwrap().is_some());

    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn memory_quests() {
    quest_flow(Bank::memory()).await;
}

#[tokio::test]
async fn postgres_quests() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    quest_flow(Bank::postgres(&url).unwrap()).await;
}

/// Do'st taklifi, bosqich mukofotlari, o'zaro hisob, haftalik reyting va kartochka.
async fn friends_flow(bank: Bank) {
    use kartaxona_server::friends::{GOLD_DAILY, GOLD_DAYS, REF_FIRST, REF_GOAL, REF_REWARD, REF_STEPS};
    let mut ids = Ids::new();
    let mut ali = ids.player();
    ali.photo = Some("https://t.me/i/userpic/320/ali.jpg".into());
    let (_, new) = bank.enter(&ali, Some("ru"), None, NOW).await.unwrap();
    assert!(new, "birinchi kirish");
    let (_, new) = bank.enter(&ali, None, None, NOW).await.unwrap();
    assert!(!new, "ikkinchi kirish");
    let ali = ali.id;
    assert_eq!(bank.contact(ali).await.unwrap(), Some((Some("ru".into()), true)));
    assert_eq!(bank.contact(ids.player().id).await.unwrap(), None);

    // Taklif: bir marta, o'zini va noma'lum odamni emas.
    let vali = fresh(&bank, &mut ids).await;
    assert!(!bank.refer(vali, vali).await.unwrap());
    let ghost = ids.player().id;
    assert!(!bank.refer(vali, ghost).await.unwrap());
    assert!(bank.refer(vali, ali).await.unwrap());
    assert!(!bank.refer(vali, ali).await.unwrap(), "ikkinchi marta sanalmaydi");
    let other = fresh(&bank, &mut ids).await;
    assert!(!bank.refer(vali, other).await.unwrap(), "boshqa odam ham «taklif» qila olmaydi");
    assert!(!bank.refer(ali, vali).await.unwrap(), "bir-birini taklif qilish mukofot bermaydi");
    let r = bank.my_ref(vali).await.unwrap().expect("taklif bor");
    assert_eq!((r.from.id, r.games, r.goal, r.reward, r.first), (ali, 0, REF_GOAL, REF_REWARD, REF_FIRST));
    assert!(r.from.photo.is_some());
    assert_eq!(bank.my_ref(ali).await.unwrap(), None);

    // Kirgan, lekin o'ynamagan do'st: bir marta eslatiladi, ilovada turgan yoki «yozmang» degan odamga emas.
    let mine = |l: Vec<kartaxona_server::friends::IdleRefs>| l.into_iter().find(|r| r.inviter == ali);
    assert_eq!(mine(bank.claim_idle_refs(3_600, DAY as i64, &[]).await.unwrap()), None, "hali erta");
    assert_eq!(mine(bank.claim_idle_refs(0, DAY as i64, &[ali]).await.unwrap()), None, "ilovada");
    bank.set_ai_letters(ali, false).await.unwrap();
    assert_eq!(mine(bank.claim_idle_refs(0, DAY as i64, &[]).await.unwrap()), None, "yozmang degan");
    bank.set_ai_letters(ali, true).await.unwrap();
    let r = mine(bank.claim_idle_refs(0, DAY as i64, &[]).await.unwrap()).expect("eslatma");
    assert_eq!((r.names.len(), r.lang.as_deref()), (1, Some("ru")));
    assert_eq!(mine(bank.claim_idle_refs(0, 0, &[]).await.unwrap()), None, "har do'st uchun bir marta");
    let late = fresh(&bank, &mut ids).await;
    assert!(bank.refer(late, ali).await.unwrap());
    assert_eq!(mine(bank.claim_idle_refs(0, DAY as i64, &[]).await.unwrap()), None, "kuniga ko'pi bilan bitta");

    // Mukofot faqat do'st o'ynagandan keyin, ikkala tomonga, bir marta: birinchi o'yindan keyin bir qismi.
    for n in 1..REF_GOAL {
        let g = bank.ref_game(vali).await.unwrap().expect("taklif bor");
        let got = WELCOME_BONUS + REF_FIRST;
        assert_eq!((g.inviter, g.games, g.paid), (ali, n, None));
        assert_eq!(g.first, (n == 1).then_some((got, got)));
        assert_eq!((balance(&bank, ali).await, balance(&bank, vali).await), (got, got));
        let r = bank.my_ref(vali).await.unwrap().unwrap();
        assert_eq!((r.reward, r.first), (REF_REWARD - REF_FIRST, 0));
    }
    let paid = bank.ref_game(vali).await.unwrap().unwrap().paid.expect("shart bajarildi");
    assert_eq!((paid.count, paid.steps.len(), paid.coins), (1, 0, REF_REWARD - REF_FIRST));
    assert_eq!((paid.invitee_balance, paid.inviter_balance), (WELCOME_BONUS + REF_REWARD, WELCOME_BONUS + REF_REWARD));
    assert_eq!(bank.ref_game(vali).await.unwrap(), None);
    assert_eq!(bank.my_ref(vali).await.unwrap(), None);
    assert_eq!(balance(&bank, vali).await, WELCOME_BONUS + REF_REWARD);
    assert_eq!(bank.history(ali, 1).await.unwrap()[0].kind, "friend");

    // Bosqichlar: 3 do'st tanga, 5 do'st tanga va sotilmaydigan karta orqasi.
    let mut want = WELCOME_BONUS + REF_REWARD;
    for n in 2..=5i64 {
        let f = fresh(&bank, &mut ids).await;
        assert!(bank.refer(f, ali).await.unwrap());
        for _ in 1..REF_GOAL {
            bank.ref_game(f).await.unwrap();
        }
        let paid = bank.ref_game(f).await.unwrap().unwrap().paid.unwrap();
        assert_eq!(paid.count, n);
        let step = REF_STEPS.iter().find(|s| s.n == n);
        assert_eq!(paid.steps.first(), step, "{n} do'st");
        assert_eq!(paid.gold, n == 5, "oltin a'zolik har beshinchi do'stda");
        want += REF_REWARD + step.map_or(0, |s| s.coins);
        assert_eq!(paid.inviter_balance, want);
    }
    // Oltin a'zolik: 30 kun, kunlik sovg'a ikki barobar, muddat tugagach oddiysi.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let month = GOLD_DAYS as u64 * DAY;
    let w = bank.wallet(ali, now).await.unwrap();
    assert!(w.gold_left_s > month - 60 && w.gold_left_s <= month + 1, "{}", w.gold_left_s);
    assert_eq!(w.daily_amount, w.calendar[0] * GOLD_DAILY);
    let (w, got) = bank.claim_daily(ali, now).await.unwrap();
    assert_eq!(got, Some(w.calendar[0] * GOLD_DAILY));
    want += w.calendar[0] * GOLD_DAILY;
    assert_eq!(w.balance, want);
    let later = now + month + DAY;
    assert_eq!(bank.wallet(ali, later).await.unwrap().gold_left_s, 0);
    let (w, got) = bank.claim_daily(ali, later).await.unwrap();
    assert_eq!(got, Some(w.calendar[1]));
    assert_eq!((bank.ref_count(ali).await.unwrap(), bank.ref_count(vali).await.unwrap()), (5, 0));
    assert_eq!(bank.wallet(vali, now).await.unwrap().gold_left_s, 0);
    let shop = bank.shop(ali).await.unwrap();
    assert!(shop.iter().any(|i| i.id == "back:dost" && i.owned && i.price.is_none()));
    assert_eq!(bank.equip(ali, "back:dost").await.unwrap().back, "back:dost");

    // O'ynab bo'lgan odam «yangi» emas: do'st bo'ladi, mukofot yo'q.
    let old = fresh(&bank, &mut ids).await;
    let s = bank.game_stats(old, false, false, NOW).await.unwrap();
    assert_eq!((s.games, s.wins, s.streak, s.points), (1, 0, 0, 0));
    assert!(!bank.refer(old, ali).await.unwrap());
    assert_eq!(bank.my_ref(old).await.unwrap(), None);
    assert_eq!(bank.pair_score(ali, old).await.unwrap(), Some((0, 0)));

    // Ketma-ket g'alaba va eng yaxshi natija.
    for (won, streak, best) in [(true, 1, 1), (true, 2, 2), (false, 0, 2), (true, 1, 2)] {
        let s = bank.game_stats(ali, won, true, NOW).await.unwrap();
        assert_eq!((s.streak, s.best, s.points), (streak, best, if won { 3 } else { 1 }));
    }

    // O'zaro hisob: har kim o'z tomonidan ko'radi; begonalar uchun yozilmaydi.
    assert_eq!(bank.pair_game(ali, vali, Some(ali), false).await.unwrap(), Some((1, 0)));
    assert_eq!(bank.pair_game(vali, ali, Some(vali), false).await.unwrap(), Some((1, 1)));
    assert_eq!(bank.pair_game(vali, ali, Some(vali), false).await.unwrap(), Some((2, 1)));
    assert_eq!(bank.pair_score(ali, vali).await.unwrap(), Some((1, 2)));
    let stranger = fresh(&bank, &mut ids).await;
    assert_eq!(bank.pair_game(stranger, vali, Some(stranger), false).await.unwrap(), None);
    assert_eq!(bank.pair_score(stranger, vali).await.unwrap(), None);
    assert_eq!(
        bank.pair_game(stranger, vali, None, true).await.unwrap(),
        Some((0, 0)),
        "yopiq stolda do'st bo'lishadi"
    );

    // Do'stlar ekrani: men ham ro'yxatda, haftalik ochko bo'yicha.
    bank.game_stats(vali, true, true, NOW).await.unwrap();
    let v = bank.friends(ali, NOW).await.unwrap();
    assert_eq!((v.invited, v.goal, v.reward, v.pending.len(), v.calls), (5, REF_GOAL, REF_REWARD, 1, true));
    assert_eq!(v.list.len(), 8, "men, besh taklif, hali o'ynamagani va old");
    assert_eq!((v.list[0].who.id, v.list[0].me, v.list[0].points), (ali, true, 10));
    assert_eq!((v.list[1].who.id, v.list[1].points, v.list[1].wins, v.list[1].losses), (vali, 3, 1, 2));
    assert!(v.list.iter().filter(|f| f.me).count() == 1 && v.week_left_s > 0);
    // Botdagi `/top`: ochko kamayib boradi, o'rnim ro'yxatdagi joyimga mos (bazada boshqa sinovlar ham bor).
    let top = bank.week_top(ali, 5000, NOW).await.unwrap();
    let (place, points) = top.me.unwrap();
    assert_eq!((points, top.rows[place as usize - 1].1), (10, 10));
    assert!(top.rows.windows(2).all(|w| w[0].1 >= w[1].1) && top.rows.iter().all(|r| r.1 > 0));
    assert_eq!(bank.week_top(ali, 1, NOW).await.unwrap().rows.len(), 1);
    assert_eq!(bank.week_top(ali, 10, NOW + 7 * DAY).await.unwrap().me, None);
    // Yangi haftada ochko noldan, o'zaro hisob qoladi.
    let v = bank.friends(ali, NOW + 7 * DAY).await.unwrap();
    assert!(v.list.iter().all(|f| f.points == 0));
    assert!(v.list.iter().any(|f| f.who.id == vali && f.losses == 2));
    // Kutilayotgan do'st necha o'yin o'ynagani ko'rinadi.
    let f = fresh(&bank, &mut ids).await;
    bank.refer(f, ali).await.unwrap();
    bank.ref_game(f).await.unwrap();
    let v = bank.friends(ali, NOW).await.unwrap();
    let p = &v.pending;
    assert_eq!((p.len(), p[0].who.id, p[0].games, p[0].left), (2, f, 1, REF_REWARD - REF_FIRST));
    assert_eq!((p[1].who.id, p[1].games, p[1].left), (late, 0, REF_REWARD));

    // Takliflar reytingi: faqat o'ynagan do'stlar, oxirgi 30 kun; onlayn ro'yxatda reyting va ruxsat.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let top = bank.top_inviters(ali, 5000, now).await.unwrap();
    let mine = top.iter().find(|r| r.me).expect("men borman");
    assert_eq!(mine.count, 5);
    assert!(top.windows(2).all(|w| w[0].count >= w[1].count));
    assert!(bank.top_inviters(ali, 5000, now + 31 * DAY).await.unwrap().iter().all(|r| !r.me));
    let p = bank.people(&[ali, vali, ghost], 10, now).await.unwrap();
    assert_eq!(p.iter().map(|x| (x.who.id, x.rating, x.busy)).collect::<Vec<_>>(), {
        let mut v = vec![(ali, 1000, false), (vali, 1000, false)];
        v.sort();
        v
    });
    bank.set_calls(ali, false).await.unwrap();
    assert_eq!(bank.people(&[ali, vali], 10, now).await.unwrap().len(), 1);
    assert!(!bank.contact(ali).await.unwrap().unwrap().1 && !bank.friends(ali, NOW).await.unwrap().calls);
    bank.set_calls(ali, true).await.unwrap();
    assert!(bank.friends(ali, NOW).await.unwrap().calls);

    let c = bank.player_card(ali, vali, "bura", 5).await.unwrap().expect("bor");
    assert_eq!((c.who.id, c.level, c.games, c.wins, c.best, c.rating), (ali, 1, 4, 3, 2, 1000));
    assert_eq!(c.score, Some((2, 1)), "vali tomonidan");
    assert_eq!(bank.player_card(ghost, vali, "bura", 5).await.unwrap(), None);
    assert_eq!(bank.player_card(ali, ghost, "durak", 5).await.unwrap().unwrap().score, None);

    let st = bank.stats().await.unwrap();
    assert!(st.invited >= 6 && st.invited_active >= 5 && st.invited > st.invited_active);
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Ikki do'st shartni bir vaqtda bajaradi: bosqich aynan bir marta beriladi.
async fn friends_race(bank: Bank) {
    use kartaxona_server::friends::{REF_GOAL, REF_REWARD, REF_STEPS};
    let mut ids = Ids::new();
    let ali = fresh(&bank, &mut ids).await;
    let mut friends = Vec::new();
    for _ in 0..REF_STEPS[0].n {
        let f = fresh(&bank, &mut ids).await;
        assert!(bank.refer(f, ali).await.unwrap());
        for _ in 1..REF_GOAL {
            bank.ref_game(f).await.unwrap();
        }
        friends.push(f);
    }
    let jobs: Vec<_> = friends
        .iter()
        .flat_map(|&f| [f, f])
        .map(|f| {
            let bank = bank.clone();
            tokio::spawn(async move { bank.ref_game(f).await.unwrap().and_then(|g| g.paid).map(|p| p.steps.len()) })
        })
        .collect();
    let mut steps = 0;
    let mut paid = 0;
    for j in jobs {
        if let Some(n) = j.await.unwrap() {
            paid += 1;
            steps += n;
        }
    }
    assert_eq!((paid, steps), (REF_STEPS[0].n, 1));
    assert_eq!(balance(&bank, ali).await, WELCOME_BONUS + REF_STEPS[0].n * REF_REWARD + REF_STEPS[0].coins);
}

#[tokio::test]
async fn memory_friends() {
    friends_flow(Bank::memory()).await;
    friends_race(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_friends() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    friends_flow(Bank::postgres(&url).unwrap()).await;
    friends_race(Bank::postgres(&url).unwrap()).await;
}

/// Viloyatlar jangi: tanlash, ochko, kunlik chegara, o'rinlar, yakun va sovrin.
async fn battle_flow(bank: Bank) {
    use kartaxona_server::battle::{BattleMe, GOLD_ALL, GOLD_TOP, MIN_WINS, TOP_N};
    let mut ids = Ids::new();
    let now = NOW as i64;
    let day = DAY as i64;
    assert_eq!(bank.battle_latest().await.unwrap(), None);
    let b = bank.battle_start(1, 15, 100_000, 10_000, now).await.unwrap().expect("boshlandi");
    assert_eq!((b.ends_at - b.starts_at, b.closed_at), (15 * day, None));
    assert_eq!(bank.battle_start(1, 7, 5, 5, now).await.unwrap(), None, "bir vaqtda bitta jang");
    assert_eq!(bank.battle_latest().await.unwrap(), Some(b.clone()));

    let mut p = Vec::new();
    for _ in 0..12 {
        p.push(fresh(&bank, &mut ids).await);
    }
    let one = |v: Vec<kartaxona_server::battle::Scored>| {
        assert_eq!(v.len(), 1);
        (v[0].region.clone(), v[0].wins, v[0].counted)
    };
    // Tanlanmagan bo'lsa ochko yo'q, birinchi ochkogacha almashadi, keyin yo'q.
    assert_eq!(one(bank.battle_score(b.id, &[p[0]], now).await.unwrap()), (None, 0, false));
    assert_eq!(bank.battle_me(b.id, p[0]).await.unwrap(), None);
    assert_eq!(bank.battle_join(b.id, p[0], "buxoro", now).await.unwrap().as_deref(), Some("buxoro"));
    assert_eq!(bank.battle_join(b.id, p[0], "xorazm", now).await.unwrap().as_deref(), Some("xorazm"));
    let me = |region: &str, wins, place| Some(BattleMe { region: region.into(), wins, place });
    assert_eq!(bank.battle_me(b.id, p[0]).await.unwrap(), me("xorazm", 0, 0));

    // Kunlik chegara yo'q: bir raqib ustidan har bir g'alaba ochko.
    bank.battle_join(b.id, p[1], "navoiy", now).await.unwrap();
    for i in 1..=8 {
        assert_eq!(one(bank.battle_score(b.id, &[p[0]], now + 1).await.unwrap()), (Some("xorazm".into()), i, true));
    }
    assert_eq!(one(bank.battle_score(b.id, &[p[1]], now + 2).await.unwrap()), (Some("navoiy".into()), 1, true));
    assert!(bank.battle_score(b.id, &[p[0]], now + day).await.unwrap()[0].counted);
    assert_eq!(bank.battle_join(b.id, p[0], "buxoro", now + day).await.unwrap().as_deref(), Some("xorazm"));

    // Bir nechta g'olib (Durak): har biri o'z viloyatiga.
    bank.battle_join(b.id, p[3], "xorazm", now).await.unwrap();
    bank.battle_join(b.id, p[4], "navoiy", now).await.unwrap();
    let v = bank.battle_score(b.id, &[p[4], p[3], p[5]], now + 5).await.unwrap();
    assert_eq!(v.iter().filter(|s| s.counted).count(), 2);
    assert_eq!(v.iter().filter(|s| s.region.is_none()).map(|s| s.player).collect::<Vec<_>>(), [p[5]]);
    // G'olib yo'q: hech narsa.
    assert!(bank.battle_score(b.id, &[], now).await.unwrap().is_empty());

    // Jadval: xorazm 9 + 1, navoiy 1 + 1.
    let t = bank.battle_regions(b.id).await.unwrap();
    let row = |i: usize| (t[i].id.as_str(), t[i].wins, t[i].players);
    assert_eq!((t.len(), row(0), row(1)), (14, ("xorazm", 10, 2), ("navoiy", 2, 2)));
    assert!(t[2..].iter().all(|r| r.wins == 0));
    let top = bank.battle_top(b.id, "xorazm", 10).await.unwrap();
    assert_eq!(top.iter().map(|x| (x.id, x.wins)).collect::<Vec<_>>(), [(p[0], 9), (p[3], 1)]);
    assert_eq!(bank.battle_me(b.id, p[3]).await.unwrap(), me("xorazm", 1, 2));
    assert_eq!(bank.battle_top(b.id, "xorazm", 1).await.unwrap().len(), 1);

    // Eng zo'r beshlik: MIN_WINS dan kam yutgan katta sovrin olmaydi. Teng ochkoda oldin yetgani yuqorida.
    for (i, &q) in p[5..12].iter().enumerate() {
        bank.battle_join(b.id, q, "xorazm", now).await.unwrap();
        for _ in 0..if i < 4 { MIN_WINS } else { MIN_WINS - 1 } {
            bank.battle_score(b.id, &[q], now + 100 + i as i64).await.unwrap();
        }
    }
    bank.battle_join(b.id, p[2], "xorazm", now).await.unwrap();
    assert_eq!(bank.battle_me(b.id, p[6]).await.unwrap(), me("xorazm", MIN_WINS, 2));

    // Muddat tugadi: ochko ham, tanlash ham yopiq; ikki nusxa birga yopsa ham sovrin bir marta.
    assert_eq!(bank.battle_close(b.id, b.ends_at - 1).await.unwrap(), None, "hali vaqti bor");
    assert!(bank.battle_score(b.id, &[p[0]], b.ends_at).await.unwrap().is_empty());
    assert_eq!(bank.battle_join(b.id, p[1], "navoiy", b.ends_at).await.unwrap(), None);
    let mut jobs = Vec::new();
    for _ in 0..4 {
        let (bank, id, at) = (bank.clone(), b.id, b.ends_at + 5);
        jobs.push(tokio::spawn(async move { bank.battle_close(id, at).await.unwrap() }));
    }
    let mut closed = Vec::new();
    for j in jobs {
        closed.extend(j.await.unwrap());
    }
    assert_eq!(closed.len(), 1, "bir marta yopiladi");
    let c = &closed[0];
    assert_eq!(c.winner.as_deref(), Some("xorazm"));
    let best: Vec<i64> = c.prizes.iter().filter(|x| x.top).map(|x| x.player).collect();
    assert_eq!(best, p[5..9], "beshinchisida {MIN_WINS} ta g'alaba yo'q");
    assert!(best.len() < TOP_N);
    assert_eq!(c.prizes.len(), 4 + 3 + 2, "bitta ham yutmagan p2 sovrinsiz");
    assert_eq!(balance(&bank, p[5]).await, WELCOME_BONUS + 100_000);
    assert_eq!(c.prizes[0].balance, WELCOME_BONUS + 100_000);
    assert_eq!(balance(&bank, p[0]).await, WELCOME_BONUS + 10_000);
    assert_eq!(balance(&bank, p[1]).await, WELCOME_BONUS, "boshqa viloyat");
    assert_eq!(balance(&bank, p[2]).await, WELCOME_BONUS);
    let has = |shop: Vec<kartaxona_server::progress::ShopItem>| shop.iter().any(|i| i.id == "back:toj" && i.owned);
    assert!(has(bank.shop(p[5]).await.unwrap()) && !has(bank.shop(p[0]).await.unwrap()));
    assert_eq!(bank.history(p[5], 1).await.unwrap()[0].kind, "battle");
    // Oltin a'zolik: eng zo'rlarga uzoq, qolganlarga qisqa, boshqa viloyatga yo'q.
    assert!(c.prizes.iter().all(|x| x.gold == if x.top { GOLD_TOP } else { GOLD_ALL }));
    for (q, days) in [(p[5], GOLD_TOP), (p[0], GOLD_ALL), (p[1], 0), (p[2], 0)] {
        let w = bank.wallet(q, b.ends_at as u64 + 5).await.unwrap();
        assert_eq!(w.gold_left_s, days as u64 * DAY, "{q}");
    }
    let last = bank.battle_latest().await.unwrap().unwrap();
    assert_eq!((last.winner.as_deref(), last.closed_at), (Some("xorazm"), Some(b.ends_at + 5)));

    // Keyingi jang noldan boshlanadi; bekor qilinsa sovrin yo'q va oldingisi ko'rinadi.
    let b2 = bank.battle_start(1, 3, 100, 100, b.ends_at + 10).await.unwrap().unwrap();
    assert!(b2.id > b.id);
    assert!(bank.battle_regions(b2.id).await.unwrap().iter().all(|r| r.wins == 0));
    bank.battle_join(b2.id, p[1], "navoiy", b2.starts_at).await.unwrap();
    assert!(bank.battle_score(b2.id, &[p[1]], b2.starts_at).await.unwrap()[0].counted);
    assert!(bank.battle_cancel(b2.id, b2.starts_at + 1).await.unwrap());
    assert!(!bank.battle_cancel(b2.id, b2.starts_at + 1).await.unwrap());
    assert_eq!(bank.battle_close(b2.id, b2.ends_at).await.unwrap(), None);
    assert_eq!(bank.battle_latest().await.unwrap().unwrap().id, b.id);
    // Hech kim o'ynamagan jang g'olibsiz yopiladi.
    let b3 = bank.battle_start(1, 3, 100, 100, b2.ends_at).await.unwrap().unwrap();
    assert!(b3.id > b2.id, "raqam takrorlanmaydi");
    let c = bank.battle_close(b3.id, b3.ends_at).await.unwrap().unwrap();
    assert_eq!((c.winner, c.prizes.len()), (None, 0));

    // Bir vaqtda tugagan ko'p o'yin: hech bir ochko yo'qolmaydi, qulflanib ham qolmaydi.
    let b4 = bank.battle_start(1, 3, 0, 0, b3.ends_at + 10).await.unwrap().unwrap();
    for &q in &p {
        bank.battle_join(b4.id, q, "andijon", b4.starts_at).await.unwrap();
    }
    let mut jobs = Vec::new();
    for i in 0..p.len() {
        for _ in 1..p.len() {
            let (bank, id, w, at) = (bank.clone(), b4.id, p[i], b4.starts_at + 1);
            jobs.push(tokio::spawn(async move { bank.battle_score(id, &[w], at).await.unwrap()[0].counted }));
        }
    }
    for j in jobs {
        assert!(j.await.unwrap());
    }
    assert_eq!(bank.battle_regions(b4.id).await.unwrap()[0].wins, (p.len() * (p.len() - 1)) as i64);
    // Sovrinsiz jang ham yopiladi: eng zo'rlar karta orqasini oladi.
    let c = bank.battle_close(b4.id, b4.ends_at).await.unwrap().unwrap();
    assert_eq!(c.prizes.len(), p.len(), "tangasiz jangda ham oltin a'zolik beriladi");
    assert_eq!((c.prizes.iter().filter(|x| x.top).count(), c.prizes.iter().all(|x| x.amount == 0)), (TOP_N, true));

    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn memory_battle() {
    battle_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_battle() {
    let Some((url, schema)) = common::pg_schema().await else { return };
    Bank::migrate(&url).await.unwrap();
    battle_flow(Bank::postgres(&url).unwrap()).await;
    common::drop_schema(&url, &schema).await;
}

/// AI raqib admin hamyonidan o'ynaydi: yutsa garov adminga, yutqazsa odamga o'tadi. Tanga yaratilmaydi.
async fn ai_flow(bank: Bank) {
    let mut ids = Ids::new();
    let (a, admin) = (fresh(&bank, &mut ids).await, fresh(&bank, &mut ids).await);
    let sum = async |bank: &Bank| (balance(bank, a).await, balance(bank, admin).await);
    let ai = |seats: &[(i64, u32)]| Ai { stake: 1_000, seats: seats.to_vec() };
    let start = WELCOME_BONUS;
    let minted = bank.audit().await.unwrap().1;

    // AI kuchi: yangi odam bilan sodda; yutgan sari kuchayadi, yutqazsa pasayadi; Bura va Durak alohida.
    use kartaxona_server::{
        protocol::GameKind::*,
        skill::{Power, NEW},
    };
    assert_eq!(bank.ai_skill(&[admin, a], Durak).await.unwrap(), [(admin, NEW), (a, NEW)]);
    bank.ai_met(Power::Normal, Durak, 2, &[(a, true), (admin, false)]).await.unwrap();
    bank.ai_met(Power::Normal, Durak, 2, &[(a, true)]).await.unwrap();
    assert_eq!(bank.ai_skill(&[a, admin], Durak).await.unwrap(), [(a, NEW + 20), (admin, NEW - 5)]);
    assert_eq!(bank.ai_skill(&[a], Bura).await.unwrap(), [(a, NEW)]);
    // «Eng kuchli»da odamning o'z kuchi o'zgarmaydi.
    bank.ai_met(Power::Max, Durak, 2, &[(a, false)]).await.unwrap();
    assert_eq!(bank.ai_skill(&[a], Durak).await.unwrap(), [(a, NEW + 20)]);

    // Odam yutdi.
    let p1 = pot("ai", 1);
    bank.hold(&p1, a, 1_000).await.unwrap();
    bank.hold_ai(&p1, admin, 1_000).await.unwrap();
    bank.hold_ai(&p1, admin, 1_000).await.unwrap(); // takror yechilmaydi
    assert_eq!(sum(&bank).await, (start - 1_000, start - 1_000));
    let out = bank.settle_table(&p1, &[(a, 1)], ai(&[(admin, 0)])).await.unwrap();
    assert_eq!((out.deltas, out.commission, out.ai), (vec![(a, 900)], 100, -1_000));
    assert_eq!(sum(&bank).await, (start + 900, start - 1_000));
    let again = bank.settle_table(&p1, &[(a, 1)], ai(&[(admin, 0)])).await.unwrap();
    assert!(again.deltas.is_empty() && again.balances.is_empty());

    // AI yutdi: garov adminning hisobiga.
    let p2 = Pot { round: 2, ..p1.clone() };
    bank.hold(&p2, a, 1_000).await.unwrap();
    bank.hold_ai(&p2, admin, 1_000).await.unwrap();
    let out = bank.settle_table(&p2, &[(HOUSE, 1)], ai(&[(admin, 1)])).await.unwrap();
    assert_eq!((out.deltas, out.ai), (vec![(a, -1_000)], 900));
    assert_eq!(out.balances, vec![(admin, start - 100)]);
    assert_eq!(sum(&bank).await, (start - 100, start - 100));

    // Admin o'z stolida o'zi ham o'ynayapti, uning nomidan ikki AI: tikishlar aralashmaydi.
    let p3 = Pot { round: 3, ..p1.clone() };
    bank.hold(&p3, admin, 1_000).await.unwrap();
    bank.hold_ai(&p3, admin, 2_000).await.unwrap();
    let out = bank.settle_table(&p3, &[(HOUSE, 6), (admin, 4)], ai(&[(admin, 6), (admin, 0)])).await.unwrap();
    assert_eq!((out.deltas, out.commission), (vec![(admin, 140)], 150));
    assert_eq!(sum(&bank).await, (start - 100, start - 100 - 150));

    // Durang va yopilgan stol: hammasi egasiga qaytadi.
    let had = sum(&bank).await;
    for round in [4, 5] {
        let p = Pot { round, ..p1.clone() };
        bank.hold(&p, a, 1_000).await.unwrap();
        bank.hold_ai(&p, admin, 1_000).await.unwrap();
        if round == 4 {
            bank.settle_table(&p, &[], ai(&[(admin, 0)])).await.unwrap();
        } else {
            bank.refund_table(&p.table_uid).await.unwrap();
        }
        assert_eq!(sum(&bank).await, had);
    }
    // Admin puli yetmasa tikish olinmaydi.
    let p6 = Pot { round: 6, ..p1.clone() };
    assert!(matches!(bank.hold_ai(&p6, admin, 1_000_000).await, Err(BankError::Funds)));
    let (inside, now) = bank.audit().await.unwrap();
    assert_eq!((inside, now), (minted, minted), "AI o'yinlari tanga yaratmaydi");

    // Eski nusxada boshlangan o'yin: AI tikishi muzlatilmagan, server hisob-kitob qiladi.
    let p7 = Pot { round: 7, ..p1.clone() };
    bank.hold(&p7, a, 1_000).await.unwrap();
    let out = bank.settle_table(&p7, &[(a, 1)], ai(&[(HOUSE, 0)])).await.unwrap();
    assert_eq!(out.deltas, vec![(a, 900)]);
    assert_eq!(balance(&bank, admin).await, had.1);
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);

    // Batafsil hisob: bugungi kun, eng faol o'yinchi va oxirgi o'yin.
    let game = kartaxona_server::admin::GameRecord {
        code: "AAAAAA".into(),
        game: "durak".into(),
        mode: "public".into(),
        stake: 1_000,
        players: 2,
        humans: 1,
        commission: 100,
        ai: 1,
        ai_profit: -1_000,
        who: "Ali, Sardor AI".into(),
        won: "Ali".into(),
    };
    bank.record_game(&game).await.unwrap();
    let i = bank.insight().await.unwrap();
    assert_eq!(i.days.len(), 7);
    assert!(i.days.windows(2).all(|w| w[0].day - w[1].day == 86_400));
    let d = &i.days[0];
    assert_eq!((d.fresh, d.played, d.games, d.staked, d.with_ai, d.commission), (2, 2, 1, 1, 1, 100));
    assert_eq!((d.ai_profit, i.top[0].id, i.top[0].games), (-1_000, a, 5));
    assert_eq!((i.recent[0].who.as_str(), i.recent[0].won.as_str()), ("Ali, Sardor AI", "Ali"));
    assert_eq!((i.kinds.len(), i.kinds[0].games), (1, 1));

    bank.set_ai_wait(45).await.unwrap();
    bank.set_ai_wait(60).await.unwrap();
    bank.set_ai_rooms(false).await.unwrap();
    bank.set_ai_calls(false).await.unwrap();
    bank.set_ai_idle(40).await.unwrap();
    let ai = |rooms, calls| AiSettings { wait: Some(60), rooms, calls, idle: 40, ..Default::default() };
    assert_eq!(bank.ai_settings().await.unwrap(), ai(false, false));
    bank.set_ai_rooms(true).await.unwrap();
    bank.set_ai_calls(true).await.unwrap();
    assert_eq!(bank.ai_settings().await.unwrap(), ai(true, true));
    bank.set_announce(false).await.unwrap();
    assert!(!bank.ai_settings().await.unwrap().announce);
    bank.set_announce(true).await.unwrap();
    assert_eq!(bank.ai_settings().await.unwrap(), ai(true, true));

    // AI kuchi har adminda alohida.
    assert!(!bank.ai_powers().await.unwrap().contains_key(&admin));
    for power in Power::ALL {
        bank.set_ai_power(admin, power).await.unwrap();
        assert_eq!(bank.ai_powers().await.unwrap().get(&admin), Some(&power));
        assert!(bank.ai_faces().await.unwrap().iter().all(|f| f.id != admin || f.power == Some(power)));
    }
    assert!(!bank.ai_powers().await.unwrap().contains_key(&a));

    // Ovozli stol: avval faqat do'stlarga, ega o'zgartiradi.
    use kartaxona_server::voice::{VoiceMode, BAN};
    assert_eq!(bank.ai_settings().await.unwrap().voice, VoiceMode::Friends);
    for mode in [VoiceMode::All, VoiceMode::Off, VoiceMode::Friends] {
        bank.set_voice_mode(mode).await.unwrap();
        assert_eq!(bank.ai_settings().await.unwrap().voice, mode);
    }

    // Shikoyat: bir haftada uch xil odam yozsa bir kun gapira olmaydi, eski shikoyat hisoblanmaydi.
    let day = 86_400;
    let now = 2_000_000_000;
    let who = [admin, 990_001, 990_002, 990_003];
    for id in &who[1..] {
        bank.ensure_player(&PlayerInfo::new(*id, "Shikoyatchi"), None, 1).await.unwrap();
    }
    assert!(!bank.voice_report(a, who[0], now - 8 * day).await.unwrap());
    assert!(!bank.voice_report(a, who[1], now).await.unwrap());
    assert!(!bank.voice_report(a, who[1], now + 1).await.unwrap(), "bir odam ikki marta yozsa bitta");
    assert!(!bank.voice_report(a, who[2], now + 2).await.unwrap());
    assert_eq!(bank.voice_ban_left(a, now + 2).await.unwrap(), 0);
    assert!(bank.voice_report(a, who[3], now + 3).await.unwrap());
    assert_eq!(bank.voice_ban_left(a, now + 3).await.unwrap(), BAN);
    assert_eq!(bank.voice_ban_left(a, now + 3 + BAN).await.unwrap(), 0);
    assert!(!bank.voice_report(a, who[1], now + 4).await.unwrap(), "taqiqdan keyin sanoq boshidan");
    bank.set_chat_ban(admin, true).await.unwrap();
    assert!(bank.voice_ban_left(admin, now).await.unwrap() > 0, "chati yopilgan odam gapirmaydi ham");
    bank.set_chat_ban(admin, false).await.unwrap();

    // Ism va rasm: har bir admin o'zi yoqadi, adminlikdan chiqsa o'chadi.
    bank.add_admin(admin, a).await.unwrap();
    bank.set_ai_face(admin, true).await.unwrap();
    bank.set_ai_face(admin, true).await.unwrap();
    assert_eq!(bank.ai_faces().await.unwrap().iter().filter(|f| f.id == admin).count(), 1);
    assert!(bank.admins(&[a]).await.unwrap().iter().any(|r| r.id == admin && r.ai));
    bank.remove_admin(admin).await.unwrap();
    assert!(bank.ai_faces().await.unwrap().iter().all(|f| f.id != admin));
}

#[tokio::test]
async fn memory_ai() {
    ai_flow(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_ai() {
    let Some((url, schema)) = common::pg_schema().await else { return };
    Bank::migrate(&url).await.unwrap();
    ai_flow(Bank::postgres(&url).unwrap()).await;
    common::drop_schema(&url, &schema).await;
}

/// AI kaliti bazada ochiq turmaydi, qayta yongan server uni o'qiy oladi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_ai_keys_are_not_readable() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    let google = axum::Router::new().route("/v1beta/models", axum::routing::get(|| async { "{}" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = Some(format!("http://{}", listener.local_addr().unwrap()));
    tokio::spawn(async move { axum::serve(listener, google).await.unwrap() });
    let key = "SINOV-baza-0123456789-zzzz";
    let open = |secret: &str| Writer::new(Bank::postgres(&url).unwrap(), secret, base.clone());
    let writer = open("token");
    for k in writer.keys().await.unwrap() {
        writer.remove_key(k.id).await.unwrap();
    }
    writer.add_key(key, 1).await.unwrap();
    let pool = sqlx::PgPool::connect(&url).await.unwrap();
    let row: String = sqlx::query_scalar("select row_to_json(k)::text from ai_keys k").fetch_one(&pool).await.unwrap();
    assert!(!row.contains("SINOV") && !row.contains(&hex::encode("SINOV")), "{row}");
    let state = |rows: Vec<kartaxona_server::writer::AiKeyRow>| rows.iter().map(|k| k.bad).collect::<Vec<_>>();
    assert_eq!(state(open("token").keys().await.unwrap()), [false]);
    assert_eq!(state(open("yangi token").keys().await.unwrap()), [true], "token almashsa kalit qayta so'raladi");
    let id = writer.keys().await.unwrap()[0].id;
    writer.remove_key(id).await.unwrap();
    assert!(writer.keys().await.unwrap().is_empty());
}

/// AI xabarlari: bir marta belgilanadi, o'chirgan odamga yozilmaydi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn postgres_ai_letters() {
    let Some(url) = pg_url() else { return };
    Bank::migrate(&url).await.unwrap();
    let bank = Bank::postgres(&url).unwrap();
    let db = sqlx::PgPool::connect(&url).await.unwrap();
    let mut ids = Ids::new();
    let set = |id: i64, seen: f64, at: Option<f64>, n: i32| {
        let db = db.clone();
        async move {
            let sql = "update players set last_seen = now() - make_interval(secs => $2),
                       ai_letter_at = now() - make_interval(secs => $3), ai_letter_n = $4 where id = $1";
            sqlx::query(sql).bind(id).bind(seen).bind(at).bind(n).execute(&db).await.unwrap();
        }
    };
    let day = DAY as f64;
    let a = fresh(&bank, &mut ids).await;
    assert_eq!(bank.games_played(a).await.unwrap(), 0);
    assert!(!bank.ai_letter_claim(a).await.unwrap(), "hozirgina kirgan");
    set(a, day, None, 0).await;
    assert!(bank.ai_letter_list(100_000).await.unwrap().iter().any(|p| p.0 == a));
    assert!(bank.ai_letter_claim(a).await.unwrap());
    assert!(!bank.ai_letter_claim(a).await.unwrap(), "ikkinchi marta ketmaydi");
    // Kirmayotgan odamga oraliq uzayib boradi: 1, 2, 3 kun, keyin haftada bir.
    for (n, wait) in [(1, 1.0), (2, 2.0), (3, 3.0), (4, 7.0), (9, 7.0)] {
        set(a, 30.0 * day, Some((wait - 0.5) * day), n).await;
        assert!(!bank.ai_letter_claim(a).await.unwrap(), "{n}-xabardan keyin hali erta");
        set(a, 30.0 * day, Some(wait * day), n).await;
        assert!(bank.ai_letter_claim(a).await.unwrap(), "{n}-xabardan keyin vaqti keldi");
    }
    set(a, 30.0 * day, Some(20.0 * day), 1_000).await;
    assert!(!bank.ai_letter_claim(a).await.unwrap(), "botni to'xtatgan");
    set(a, 2.0 * day, Some(4.0 * day), 4).await;
    bank.ai_letter_blocked(a).await.unwrap();
    bank.set_ai_letters(a, false).await.unwrap();
    assert!(!bank.ai_letter_claim(a).await.unwrap(), "o'zi o'chirgan");
    bank.set_ai_letters(a, true).await.unwrap();
    assert!(bank.ai_letter_claim(a).await.unwrap(), "qaytib kirgan va yoqqan");
}

#[tokio::test]
async fn postgres_yandex_wait_is_persistent_and_separate() {
    let Some((url, schema)) = common::pg_schema().await else { return };
    Bank::migrate(&url).await.unwrap();
    let bank = Bank::postgres(&url).unwrap();
    bank.set_ai_wait(45).await.unwrap();
    bank.set_yandex_ai_wait(90).await.unwrap();
    let again = Bank::postgres(&url).unwrap();
    assert_eq!(again.ai_settings().await.unwrap().wait, Some(45));
    assert_eq!(again.yandex_ai_wait().await.unwrap(), 90);
    bank.set_yandex_ai_wait(0).await.unwrap();
    assert_eq!(again.ai_settings().await.unwrap().wait, Some(45));
    assert_eq!(again.yandex_ai_wait().await.unwrap(), 0);
    common::drop_schema(&url, &schema).await;
}

#[tokio::test]
async fn postgres_yandex_name_persists_without_minting_coins() {
    let Some((url, schema)) = common::pg_schema().await else { return };
    Bank::migrate(&url).await.unwrap();
    let bank = Bank::postgres(&url).unwrap();
    let mut player = PlayerInfo::new(-1_000_000_000_987, "Player");
    let before = bank.ensure_player(&player, Some("en"), NOW).await.unwrap().balance;
    bank.set_yandex_name(player.id, "Жавохир").await.unwrap();
    let reopened = Bank::postgres(&url).unwrap();
    player.name = reopened.yandex_name(player.id).await.unwrap().unwrap();
    assert_eq!(player.name, "Жавохир");
    assert_eq!(reopened.ensure_player(&player, Some("en"), NOW).await.unwrap().balance, before);
    bank.set_yandex_name(player.id, "Joho").await.unwrap();
    assert_eq!(reopened.yandex_name(player.id).await.unwrap().as_deref(), Some("Joho"));
    assert_eq!(balance(&bank, player.id).await, before);
    common::drop_schema(&url, &schema).await;
}
