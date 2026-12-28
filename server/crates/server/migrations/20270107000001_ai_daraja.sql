-- AI kuchi admin paneldan: 1 juda oson, 2 oson, 3 har odamga moslanadi, 4 kuchli, 5 eng kuchli.
alter table ai_settings add column power integer not null default 3 check (power between 1 and 5);
