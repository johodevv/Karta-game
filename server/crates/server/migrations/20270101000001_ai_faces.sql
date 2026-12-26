-- Bo'sh stolga kiradigan AI raqib qaysi adminlarning ismi va rasmi bilan o'ynaydi.
-- Har bir admin faqat o'zini, o'zi yoqadi. Faqat yangi jadval: eski server nusxasi ham ishlayveradi.
create table ai_faces (
    player_id bigint primary key references players (id),
    added_at  timestamptz not null default now()
);
