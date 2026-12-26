-- AI raqib bo'sh stolga necha soniyadan keyin kiradi (0: kirmaydi). Bitta qator; bo'lmasa serverdagi standart.
create table ai_settings (
    id     boolean primary key default true check (id),
    wait_s integer not null check (wait_s between 0 and 600)
);
