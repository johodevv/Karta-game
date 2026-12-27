-- Ilovada shuncha soniya o'ynamay turgan odamni AI o'z stoliga chaqiradi (admin paneldan o'zgaradi).
alter table ai_settings add column idle_s integer not null default 15;
