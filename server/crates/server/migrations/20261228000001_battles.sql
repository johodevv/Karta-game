-- Viloyatlar jangi: o'yinchi viloyatini tanlaydi, odamlar bilan har g'alabasi viloyatiga bitta ochko.
-- Faqat yangi jadvallar: eski server nusxasi ham shu baza bilan ishlayveradi.
create table battles (
    id         integer generated always as identity primary key,
    starts_at  bigint not null,                   -- unix soniya
    ends_at    bigint not null,
    top_prize  bigint not null check (top_prize >= 0),  -- g'olib viloyatning eng zo'rlariga, har biriga
    all_prize  bigint not null check (all_prize >= 0),  -- shu viloyatdan g'alabasi bor qolganlarga
    created_by bigint not null,
    closed_at  bigint,
    cancelled  boolean not null default false,
    winner     text,
    check (ends_at > starts_at)
);
-- Bir vaqtda faqat bitta jang.
create unique index one_open_battle on battles ((true)) where closed_at is null;

create table battle_players (
    battle_id integer not null references battles (id),
    player_id bigint not null references players (id),
    region    text not null,
    wins      integer not null default 0,
    last_win  bigint not null default 0,          -- ochko teng bo'lsa oldin yetgani yuqorida
    primary key (battle_id, player_id)
);
create index battle_players_top on battle_players (battle_id, region, wins desc);

-- Bir juftlik kuniga necha marta hisobga olingan (ikki hisob bilan ochko yig'ishga qarshi): a < b.
create table battle_pairs (
    battle_id integer not null references battles (id),
    day       integer not null,
    a         bigint not null,
    b         bigint not null,
    n         integer not null,
    primary key (battle_id, day, a, b)
);
