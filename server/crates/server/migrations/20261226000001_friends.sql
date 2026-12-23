-- Do'stlar: taklif havolasi va mukofoti, do'stlar reytingi, o'zaro hisob, o'yinchi kartochkasi.
-- Faqat yangi ustun va jadvallar: eski server nusxasi ham shu baza bilan ishlayveradi.

alter table players add column photo text;                              -- Telegram surati manzili
alter table players add column games integer not null default 0;        -- tugagan hamma o'yinlar
alter table players add column wins integer not null default 0;
alter table players add column streak integer not null default 0;       -- ketma-ket g'alaba (hozir)
alter table players add column best_streak integer not null default 0;
alter table players add column calls boolean not null default true;     -- do'stlar o'yinga chaqira oladi

-- Shu paytgacha o'ynalganlar kundalik vazifalar hisobidan tiklanadi.
update players p set games = q.g, wins = q.w
  from (select player_id, sum(games)::integer g, sum(wins)::integer w from quest_days group by player_id) q
 where q.player_id = p.id;

-- Kim kimni taklif qilgan. Mukofot taklif qilingan odam bir necha o'yin o'ynagach beriladi.
create table referrals (
    invitee     bigint primary key references players (id),
    inviter     bigint not null references players (id),
    games       integer not null default 0,
    created_at  timestamptz not null default now(),
    rewarded_at timestamptz,
    check (invitee <> inviter)
);
create index referrals_by_inviter on referrals (inviter);

-- Do'stlik va o'zaro hisob: a < b.
create table friends (
    a          bigint not null references players (id),
    b          bigint not null references players (id),
    a_wins     integer not null default 0,
    b_wins     integer not null default 0,
    created_at timestamptz not null default now(),
    last_at    timestamptz not null default now(),
    primary key (a, b),
    check (a < b)
);
create index friends_by_b on friends (b);

-- Do'stlar reytingi: haftalik ochko (hafta Toshkent vaqti bilan dushanbadan).
create table week_points (
    player_id bigint not null references players (id),
    week      integer not null,
    points    integer not null default 0,
    primary key (player_id, week)
);
create index week_points_top on week_points (week, points desc);  -- botdagi /top
