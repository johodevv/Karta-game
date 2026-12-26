-- AI odam kutib o'zi ham stol ochib turadimi. Kirish vaqti hali belgilanmagan bo'lishi mumkin.
alter table ai_settings alter column wait_s drop not null;
alter table ai_settings add column rooms boolean not null default true;
