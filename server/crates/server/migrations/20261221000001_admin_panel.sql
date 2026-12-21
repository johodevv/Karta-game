-- Admin panel: adminlar, obuna vazifalari (kanal/guruh), o'yinlar statistikasi.

alter table players add column username text;
create index players_by_username on players (lower(username));

-- Egalar `ADMIN_IDS` muhit o'zgaruvchisida. Bu jadvalda ular qo'shgan adminlar.
create table admins (
    player_id  bigint primary key references players (id),
    added_by   bigint,
    created_at timestamptz not null default now()
);

-- O'yinchi obuna bo'lib tanga oladigan kanal yoki guruh. Mukofot bir
-- o'yinchiga bir marta (daftar kaliti `task:<kanal>:<o'yinchi>`).
create table channels (
    id         bigserial primary key,
    chat_id    bigint not null unique,
    kind       text not null,                -- channel, group, supergroup
    title      text not null,
    username   text,
    link       text not null,
    reward     bigint not null check (reward between 0 and 100000),
    active     boolean not null default true,
    added_by   bigint,
    created_at timestamptz not null default now()
);

-- Tugagan o'yinlar (tikishli va tikishsiz).
create table games (
    id          bigserial primary key,
    table_code  text not null,
    game        text not null,               -- bura, durak
    mode        text not null,               -- bot, friends, public
    stake       bigint not null default 0,
    players     integer not null,
    humans      integer not null,
    commission  bigint not null default 0,
    finished_at timestamptz not null default now()
);
create index games_by_time on games (finished_at);
