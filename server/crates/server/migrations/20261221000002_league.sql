-- Ligalar va mavsumlar (TZ 18-bo'lim). Reyting har o'yin turi va mavsum
-- uchun alohida. Faqat odamlar o'rtasidagi tikishli o'yinlar hisoblanadi.

create table ratings (
    player_id  bigint not null references players (id),
    game       text not null,               -- bura, durak
    season     integer not null,
    rating     integer not null,
    peak       integer not null,
    games      integer not null default 0,
    wins       integer not null default 0,
    updated_at timestamptz not null default now(),
    primary key (player_id, game, season)
);
create index ratings_board on ratings (game, season, rating desc);

-- Bir juftlik kuniga nechta o'yinda reyting oldi (kelishilgan o'yinga qarshi).
create table rating_pairs (
    day  integer not null,
    game text not null,
    a    bigint not null,
    b    bigint not null,
    n    integer not null,
    primary key (day, game, a, b)
);

-- Yopilgan mavsumlar: mukofot bir marta beriladi.
create table seasons (
    id        integer primary key,
    closed_at timestamptz not null default now()
);
