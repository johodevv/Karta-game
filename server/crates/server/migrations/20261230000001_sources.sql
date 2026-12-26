-- Reklama havolalari: har kanalga alohida havola, qaysi biridan nechta odam kelgani ko'rinadi.
-- Faqat yangi jadvallar: eski server nusxasi ham shu baza bilan ishlayveradi.
create table sources (
    id         integer generated always as identity primary key,
    code       text not null unique,
    name       text not null,
    created_by bigint not null,
    created_at timestamptz not null default now(),
    active     boolean not null default true      -- o'chirilganining hisobi ko'rinmaydi, havolasi o'yinni ochaveradi
);

create table source_visits (
    source_id integer not null references sources (id),
    player_id bigint not null,                    -- botga kelgan, lekin o'yinni ochmagan bo'lishi mumkin: players ga bog'lanmaydi
    fresh     boolean not null,                   -- o'yinga birinchi marta shu havola bilan kelgan
    at        timestamptz not null default now(),
    primary key (source_id, player_id)
);
create index source_visits_fresh on source_visits (player_id) where fresh;
