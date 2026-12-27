-- AI ustidan g'alaba ham viloyatga ochko beradi (kuniga 5 tagacha, hamma AI bitta raqib: battle_pairs.a = 0).
-- Ketayotgan jangda shu paytgacha AI'dan yutganlarning berilmay qolgan ochkolari ham shu chegara bilan yoziladi.
with b as (
    select id, starts_at from battles where closed_at is null
), w as (
    select split_part(l.key, ':', 2) as uid, split_part(l.key, ':', 3)::bigint as round,
           l.player_id, l.amount, l.table_code, l.created_at
    from ledger l, b
    where l.kind = 'ai_win' and l.player_id is not null and l.created_at >= to_timestamp(b.starts_at)
), won as (
    select w.* from w
    -- Stolda odam ham yutqazgan bo'lsa ochko o'sha paytda berilgan. AI egalarining tikishi 2^30 dan boshlanadi.
    where (select count(*) from escrows e
           where e.table_uid = w.uid and e.round = w.round and e.status = 'settled')
        = (select count(*) from w x where x.uid = w.uid and x.round = w.round)
      -- 3-4 kishilik Bura'da ikkinchi o'rin ham tanga oladi, lekin g'alaba emas.
      and not exists (
          select 1 from games g
          where g.table_code = w.table_code and g.game = 'bura' and g.players > 2
            and g.finished_at between w.created_at - interval '1 minute' and w.created_at + interval '1 minute'
            and w.amount < g.stake * g.players * 0.45)
), per_day as (
    select b.id, floor((extract(epoch from won.created_at) + 5 * 3600) / 86400)::int as day,
           won.player_id, count(*)::int as n, max(extract(epoch from won.created_at))::bigint as last
    from b, won
    join battle_players p on p.player_id = won.player_id
    where p.battle_id = b.id
    group by 1, 2, 3
), counted as (
    insert into battle_pairs (battle_id, day, a, b, n)
    select id, day, 0, player_id, n from per_day
    on conflict (battle_id, day, a, b) do nothing
    returning battle_id, day, b as player_id, n
)
update battle_players p
set wins = p.wins + s.add, last_win = greatest(p.last_win, s.last)
from (select c.battle_id, c.player_id, sum(least(c.n, 5))::int as add, max(d.last) as last
      from counted c join per_day d on d.id = c.battle_id and d.day = c.day and d.player_id = c.player_id
      group by 1, 2) s
where p.battle_id = s.battle_id and p.player_id = s.player_id;
