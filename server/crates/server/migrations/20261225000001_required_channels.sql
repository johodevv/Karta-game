-- Majburiy kanal yoki guruh: o'yinchi a'zo bo'lmaguncha stolga o'tira olmaydi.
alter table channels add column required boolean not null default false;
