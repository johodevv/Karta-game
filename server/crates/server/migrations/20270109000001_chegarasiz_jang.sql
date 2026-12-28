-- Jangda kunlik chegara yo'q (egasining qarori): har bir g'alaba ochko. Ketayotgan jangda chegara (bir
-- raqib yoki hamma AI bilan kuniga 5 ta) sabab berilmagan ochkolar ham qaytariladi.

-- Eski server shu payt ochko yozayotgan bo'lsa kutiladi (u ham shu qatorni ushlab yozadi).
select id from battles where closed_at is null for update;

with over as (
    select p.battle_id, p.day, p.a, p.b, p.n
    from battle_pairs p join battles t on t.id = p.battle_id
    where t.closed_at is null and p.n > 5
), won as (
    -- Har o'yinning birinchi o'rni: 3-4 kishilik Bura'da ikkinchi o'rin ham tanga oladi (kamroq).
    select distinct on (1, 2)
           split_part(l.key, ':', 2) as uid, split_part(l.key, ':', 3) as round,
           l.id, l.player_id, l.kind, extract(epoch from l.created_at)::bigint as at,
           floor((extract(epoch from l.created_at) + 5 * 3600) / 86400)::int as day
    from ledger l
    where l.kind in ('win', 'ai_win') and l.player_id is not null
      and l.created_at >= (select min(to_timestamp(starts_at)) from battles where closed_at is null)
    order by 1, 2, l.amount desc, l.id
), human as (
    -- Ikki odam: chegaradan keyingi o'yinlarni kim yutgani daftardan olinadi.
    select o.battle_id, o.n, w.player_id, w.at,
           row_number() over (partition by o.battle_id, o.day, o.a, o.b order by w.id) as nth
    from over o
    join won w on w.day = o.day and w.player_id in (o.a, o.b)
    join battle_players p on p.battle_id = o.battle_id and p.player_id = w.player_id
    where o.a <> 0
      and exists (select 1 from escrows e where e.table_uid = w.uid and e.round::text = w.round and e.status = 'settled'
                    and e.player_id = case when w.player_id = o.a then o.b else o.a end)
), missed as (
    select battle_id, player_id, count(*)::int as n, max(at) as last
    from human where nth > 5 and nth <= n group by 1, 2
    union all
    select o.battle_id, o.b, o.n - 5,
           (select max(w.at) from won w where w.player_id = o.b and w.day = o.day and w.kind = 'ai_win')
    from over o where o.a = 0
), total as (
    select battle_id, player_id, sum(n)::int as n, max(last) as last from missed group by 1, 2
)
update battle_players p
set wins = p.wins + t.n, last_win = greatest(p.last_win, t.last)
from total t
where p.battle_id = t.battle_id and p.player_id = t.player_id;

-- Yangi server bu jadvalga yozmaydi. Almashish tugaguncha ishlayotgan eskisi chegaraga urilmasin.
update battle_pairs p set n = 0 from battles t where t.id = p.battle_id and t.closed_at is null;
