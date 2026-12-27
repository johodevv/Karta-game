-- AI shu odam bilan qanchalik kuchli o'ynaydi (0-100), har o'yin turi uchun alohida. Odam yutsa oshadi,
-- yutqazsa pasayadi.
create table ai_skill (
    player_id  bigint not null references players (id),
    game       text not null,
    skill      integer not null,
    games      integer not null default 0,
    updated_at timestamptz not null default now(),
    primary key (player_id, game)
);
