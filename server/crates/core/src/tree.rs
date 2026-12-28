//! AI ning uzoqni ko'rishi: yurishlar daraxti (Information Set Monte Carlo Tree Search).
//!
//! Har safar ko'rinmaydigan kartalar qaytadan taqsimlanadi va o'yin daraxt bo'ylab o'ynaladi: AI ham,
//! raqiblar ham o'ziga foydaliroq chiqqan yurishni ko'proq sinaydi. Shuning uchun AI raqibning yaxshi javobini
//! va o'zining keyingi yurishini ham hisobga oladi, vaqt esa umidli yurishlarga ketadi. Daraxt AI ko'rib
//! turgan narsadan boshlanadi, raqibning haqiqiy kartalari unga berilmaydi.

use std::time::Instant;

use crate::ai::Effort;

/// Tez o'yin: yurish variantlari, odatdagi yurish va oxirigacha o'ynash.
pub(crate) trait World: Clone {
    type Move: Copy + PartialEq;
    /// Hozir kim yuradi; `None`: o'yin tugagan (yoki kuzatilayotgan odam uchun hal bo'lgan).
    fn turn(&self) -> Option<usize>;
    fn moves(&self, seat: usize, out: &mut Vec<Self::Move>);
    fn usual(&self, seat: usize) -> Self::Move;
    fn step(&mut self, seat: usize, m: Self::Move);
    /// Shu yerdan odatdagidek oxirigacha: har o'rin uchun natija, 0 dan 1 gacha.
    fn playout(self) -> [f64; 4];
}

struct Node<M> {
    /// Bu yurishni kim qilgan va qaysi yurish.
    seat: usize,
    by: Option<M>,
    kids: Vec<u32>,
    /// Necha marta tanlangan, necha marta tanlash mumkin edi, natijalar yig'indisi (yurgan odam uchun).
    seen: f64,
    could: f64,
    won: f64,
}

/// Odatdagi yurishga boshida shuncha «oldindan ishonch».
const TRUST: f64 = 3.0;
const MAX_NODES: usize = 60_000;

/// Eng ko'p sinalgan (ya'ni eng ishonchli) yurish. `curious` kattaroq bo'lsa ko'proq variant sinaladi,
/// kichikroq bo'lsa yaxshisi chuqurroq o'rganiladi. `world`: navbatdagi xayoliy taqsimot.
pub(crate) fn think<W: World>(
    me: usize,
    effort: Effort,
    curious: f64,
    mut world: impl FnMut() -> Option<W>,
) -> Option<W::Move> {
    let root = Node { seat: me, by: None, kids: Vec::new(), seen: 0.0, could: 0.0, won: 0.0 };
    let mut tree: Vec<Node<W::Move>> = vec![root];
    let mut moves: Vec<W::Move> = Vec::with_capacity(32);
    let mut path: Vec<u32> = Vec::with_capacity(64);
    let mut open: Vec<u32> = Vec::with_capacity(32);
    for i in 0..effort.deep {
        if i % 8 == 0 && effort.until.is_some_and(|t| Instant::now() >= t) {
            break;
        }
        let Some(mut w) = world() else { continue };
        path.clear();
        let mut at = 0u32;
        while let Some(s) = w.turn() {
            moves.clear();
            w.moves(s, &mut moves);
            // Shu taqsimotda mumkin bo'lgan, daraxtda allaqachon bor yurishlar.
            open.clear();
            let mut fresh = 0;
            for k in 0..moves.len() {
                let m = moves[k];
                let kid = tree[at as usize].kids.iter().copied().find(|&x| tree[x as usize].by == Some(m));
                match kid {
                    Some(x) => open.push(x),
                    None => {
                        moves.swap(fresh, k);
                        fresh += 1;
                    }
                }
            }
            if fresh > 0 {
                // Yangi yurish: avval odatdagisi, keyin qolganlari.
                let usual = w.usual(s);
                let m = moves[..fresh].iter().copied().find(|m| *m == usual).unwrap_or(moves[i as usize % fresh]);
                let prior = if m == usual { TRUST } else { 0.0 };
                for &x in &open {
                    tree[x as usize].could += 1.0;
                }
                if tree.len() < MAX_NODES {
                    let id = tree.len() as u32;
                    let (seen, won) = (prior, prior * 0.55);
                    tree.push(Node { seat: s, by: Some(m), kids: Vec::new(), seen, could: 1.0 + prior, won });
                    tree[at as usize].kids.push(id);
                    path.push(id);
                }
                w.step(s, m);
                break;
            }
            let score = |x: u32| {
                let n = &tree[x as usize];
                n.won / n.seen + curious * ((n.could + 1.0).ln() / n.seen).sqrt()
            };
            let best = open.iter().copied().max_by(|&a, &b| score(a).total_cmp(&score(b)))?;
            for &x in &open {
                tree[x as usize].could += 1.0;
            }
            path.push(best);
            w.step(s, tree[best as usize].by.expect("ildiz emas"));
            at = best;
        }
        let result = w.playout();
        for &x in &path {
            let n = &mut tree[x as usize];
            n.seen += 1.0;
            n.won += result[n.seat];
        }
    }
    let best = tree[0].kids.iter().max_by(|&&a, &&b| tree[a as usize].seen.total_cmp(&tree[b as usize].seen))?;
    tree[*best as usize].by
}
