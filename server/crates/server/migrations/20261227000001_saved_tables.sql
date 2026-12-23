-- Server yangilanayotganda ochiq stollar shu yerda bir necha soniya turadi: yangi nusxa ularni
-- o'sha joyidan davom ettiradi (handover.rs). Odatda bo'sh. Tikishlari `escrows` da muzlagancha qoladi.
create table saved_tables (
    uid      text primary key,           -- escrows.table_uid bilan bir xil
    code     text not null,
    instance text not null,              -- qaysi nusxa qoldirgan
    state    jsonb not null,
    saved_at timestamptz not null default now()
);

-- Stollarni qabul qilishga tayyor nusxalar. O'chayotgan nusxa tikishli stolni faqat shunday nusxaga
-- qoldiradi: eski versiyaga qaytarilganda yoki server shunchaki to'xtaganda tikishlar darhol egasiga qaytadi.
create table table_heirs (
    instance text primary key,
    until    timestamptz not null
);
