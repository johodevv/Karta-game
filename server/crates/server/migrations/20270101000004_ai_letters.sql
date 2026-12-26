-- AI raqib o'yinchilarni o'ziga chaqiradi: ilovadagini taklif bilan, uzoqdagini bot xabari bilan.
alter table ai_settings add column calls boolean not null default true;
-- Shu odam AI xabarlarini oladimi, oxirgisi qachon yozilgan va kirmasdan nechtasini olgan.
alter table players add column ai_letters boolean not null default true;
alter table players add column ai_letter_at timestamptz;
alter table players add column ai_letter_n integer not null default 0;
