-- AI kuchi endi har adminda alohida: uning nomidan o'ynaydigan AI shu kuchda (1 juda oson … 5 eng kuchli).
-- Qator bo'lmasa o'yin egasiniki eng kuchli, boshqalarniki odamga moslashadi. `ai_settings.power` endi o'qilmaydi.
create table ai_power (
    player_id bigint primary key references players (id) on delete cascade,
    power integer not null check (power between 1 and 5)
);
