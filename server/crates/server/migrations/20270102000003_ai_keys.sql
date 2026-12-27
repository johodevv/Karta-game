-- Xabar yozadigan AI kalitlari (egasi admin paneldan qo'shadi). Kalit shifrlangan holda turadi, ochilishi uchun
-- bot tokeni kerak; `tail` faqat oxirgi 4 belgi, ro'yxatda tanib olish uchun.
create table ai_keys (
    id bigint generated always as identity primary key,
    sealed text not null,
    tail text not null,
    added_by bigint not null,
    created_at timestamptz not null default now()
);
