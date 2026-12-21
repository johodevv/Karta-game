-- O'yinchi rivoji: 30 kunlik kalendar, daraja va tajriba, bezaklar do'koni, chat taqiqi.

-- Kalendarda olingan kunlar (0–29). Kun o'tkazib yuborilsa to'xtab turadi.
alter table wallets add column daily_streak integer not null default 0;

alter table players add column xp bigint not null default 0;
alter table players add column table_skin text;
alter table players add column back_skin text;
alter table players add column chat_banned boolean not null default false;

-- O'yinchidagi bezaklar (sotib olingan yoki mukofot). Tekinlari yozilmaydi.
create table items (
    player_id bigint not null references players (id),
    item      text not null,
    got_at    timestamptz not null default now(),
    primary key (player_id, item)
);
