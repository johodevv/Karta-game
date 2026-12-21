-- Tanga daftari (TZ K09, K16, 18-bo'lim).
-- Balans faqat shu jadvallar orqali, bitta tranzaksiyada o'zgaradi.
-- Tanga haqiqiy pulga yoki Stars'ga qaytarilmaydi.

create table players (
    id         bigint primary key,           -- Telegram foydalanuvchi id (sinovda manfiy)
    name       text not null,
    lang       text,
    created_at timestamptz not null default now(),
    last_seen  timestamptz not null default now()
);

create table wallets (
    player_id  bigint primary key references players (id),
    balance    bigint not null default 0 check (balance >= 0),
    last_daily integer                       -- oxirgi kunlik sovg'a: UTC kun raqami
);

-- Har bir o'zgarish bitta qator. `key` takrorlanmaydi: bir sabab uchun
-- tanga ikki marta yozilmaydi (qayta yuborish, ikki bosish, qayta ulanish).
create table ledger (
    id            bigserial primary key,
    key           text not null unique,
    kind          text not null,             -- welcome, daily, stake, refund, win, fee
    player_id     bigint references players (id),  -- NULL: server komissiyasi
    amount        bigint not null,
    balance_after bigint,
    table_code    text,
    created_at    timestamptz not null default now()
);
create index ledger_by_player on ledger (player_id, id desc);

-- Stolga tikilgan, hali taqsimlanmagan tangalar. Bir o'yinchi bitta o'yinda
-- faqat bitta faol tikishga ega bo'ladi.
create table escrows (
    id         bigserial primary key,
    table_uid  text not null,               -- stolning shu nusxasi (kod qayta ishlatilishi mumkin)
    round      integer not null,            -- stoldagi o'yin raqami
    player_id  bigint not null references players (id),
    amount     bigint not null check (amount > 0),
    status     text not null default 'held' check (status in ('held', 'settled', 'refunded')),
    instance   text not null,               -- qaysi server nusxasi ushlab turibdi
    table_code text not null,
    created_at timestamptz not null default now(),
    closed_at  timestamptz
);
create unique index escrows_one_hold on escrows (table_uid, round, player_id) where status = 'held';
create index escrows_held_by_table on escrows (table_uid) where status = 'held';
create index escrows_held_by_instance on escrows (instance) where status = 'held';
