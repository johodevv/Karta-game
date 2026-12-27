-- AI endi admin hamyonidan o'ynaydi (`ai_stake`, `ai_gain`). O'yin tarixida kimlar o'ynagani va AI natijasi turadi:
-- admin paneldagi statistika shundan.
alter table games
    add column ai integer not null default 0,
    add column ai_profit bigint not null default 0,
    add column who text not null default '',
    add column won text not null default '';
update games set ai = greatest(players - humans, 0) where mode = 'public';
create index if not exists ledger_by_time on ledger (created_at);
