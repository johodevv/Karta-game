-- Kundalik vazifalar: o'yinchining bugungi (Toshkent kuni) o'yin hisoblari.
-- Mukofot daftarga `quest` yozuvi bilan tushadi, kalit
-- `quest:<o'yinchi>:<kun>:<vazifa>` (bir kunda bir marta).
create table quest_days (
    player_id  bigint not null references players (id),
    day        integer not null,              -- Toshkent vaqti bo'yicha kun raqami
    games      integer not null default 0,
    wins       integer not null default 0,
    bura_wins  integer not null default 0,
    durak_wins integer not null default 0,
    online     integer not null default 0,    -- odamlar bilan o'ynalgan o'yinlar
    primary key (player_id, day)
);
