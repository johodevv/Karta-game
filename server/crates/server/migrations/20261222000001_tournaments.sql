-- Turnirlar: holat JSON ko'rinishida (qavs, qatnashchilar, sovrinlar).
-- Badallar `escrows` jadvalida `table_uid = 'tour:<id>'` bilan muzlatiladi.
create table if not exists tournaments (
    id text primary key,
    status text not null,
    data jsonb not null,
    updated_at timestamptz not null default now()
);

create index if not exists tournaments_active on tournaments (status) where status in ('registering', 'running');
