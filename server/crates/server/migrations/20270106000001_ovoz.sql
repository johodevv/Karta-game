-- Ovozli stol: kimlarga ochiq (0 yopiq, 1 faqat do'stlar, 2 hammaga), shikoyatlar va bir kunlik jimlik.
alter table ai_settings add column voice integer not null default 1 check (voice between 0 and 2);
create table voice_reports (
    target bigint not null references players (id) on delete cascade,
    reporter bigint not null references players (id) on delete cascade,
    at bigint not null,
    primary key (target, reporter)
);
create table voice_bans (
    player_id bigint primary key references players (id) on delete cascade,
    until_at bigint not null
);
