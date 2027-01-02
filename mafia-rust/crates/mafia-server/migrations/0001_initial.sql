-- Independent namespace. Never alters KartaXona or Django tables.
CREATE SCHEMA IF NOT EXISTS mafia;
CREATE TABLE IF NOT EXISTS mafia.schema_versions (
    version integer PRIMARY KEY,
    applied_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mafia.profiles (
    telegram_id bigint PRIMARY KEY CHECK (telegram_id > 0),
    display_name varchar(32) NOT NULL,
    language_code varchar(16) NOT NULL DEFAULT 'uz',
    games_played bigint NOT NULL DEFAULT 0 CHECK (games_played >= 0),
    games_won bigint NOT NULL DEFAULT 0 CHECK (games_won BETWEEN 0 AND games_played),
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mafia.inbox (
    bot_id bigint NOT NULL CHECK (bot_id > 0),
    update_id bigint NOT NULL,
    received_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bot_id, update_id)
);
CREATE TABLE IF NOT EXISTS mafia.outbox (
    id bigserial PRIMARY KEY,
    bot_id bigint NOT NULL,
    update_id bigint NOT NULL,
    chat_id bigint NOT NULL,
    payload jsonb NOT NULL,
    delivered_at timestamptz,
    failed_at timestamptz,
    attempts integer NOT NULL DEFAULT 0,
    retry_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (bot_id, update_id),
    FOREIGN KEY (bot_id, update_id) REFERENCES mafia.inbox(bot_id, update_id)
);
-- Pre-release schema is also safe to reapply to the local development fixture.
ALTER TABLE mafia.outbox ADD COLUMN IF NOT EXISTS failed_at timestamptz;
CREATE INDEX IF NOT EXISTS mafia_outbox_pending ON mafia.outbox (retry_at, id) WHERE delivered_at IS NULL;
CREATE TABLE IF NOT EXISTS mafia.game_snapshots (
    id bigserial PRIMARY KEY,
    chat_id bigint NOT NULL,
    revision bigint NOT NULL DEFAULT 0 CHECK (revision >= 0),
    active boolean NOT NULL DEFAULT true,
    snapshot jsonb NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS mafia_one_active_group_game ON mafia.game_snapshots(chat_id) WHERE active;
INSERT INTO mafia.schema_versions(version) VALUES (1) ON CONFLICT DO NOTHING;
