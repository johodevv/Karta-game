CREATE TABLE IF NOT EXISTS mafia.rooms (
    id bigserial PRIMARY KEY,
    code varchar(12) NOT NULL UNIQUE,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    mode varchar(16) NOT NULL CHECK (mode IN ('mafia','bunker')),
    capacity integer NOT NULL CHECK (capacity BETWEEN 4 AND 25),
    visibility varchar(16) NOT NULL CHECK (visibility IN ('public','private')),
    phase varchar(24) NOT NULL DEFAULT 'lobby',
    snapshot jsonb NOT NULL,
    sequence bigint NOT NULL DEFAULT 0,
    deadline bigint,
    started_at bigint,
    settled boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS mafia_rooms_due ON mafia.rooms(deadline) WHERE deadline IS NOT NULL;
CREATE TABLE IF NOT EXISTS mafia.room_members (
    room_id bigint NOT NULL REFERENCES mafia.rooms(id),
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    active boolean NOT NULL DEFAULT true,
    forfeited boolean NOT NULL DEFAULT false,
    last_seen bigint NOT NULL,
    PRIMARY KEY(room_id,owner)
);
CREATE UNIQUE INDEX IF NOT EXISTS mafia_one_active_room_per_user ON mafia.room_members(owner) WHERE active;
CREATE TABLE IF NOT EXISTS mafia.room_choices (
    room_id bigint NOT NULL REFERENCES mafia.rooms(id),
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    revision bigint NOT NULL,
    PRIMARY KEY(room_id,owner,revision)
);
CREATE TABLE IF NOT EXISTS mafia.live_rewards (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    day date NOT NULL,
    slot integer NOT NULL CHECK (slot BETWEEN 1 AND 3),
    room_id bigint NOT NULL REFERENCES mafia.rooms(id),
    PRIMARY KEY(owner,day,slot),
    UNIQUE(owner,room_id)
);
CREATE TABLE IF NOT EXISTS mafia.trade_offers (
    id bigserial PRIMARY KEY,
    room_id bigint NOT NULL REFERENCES mafia.rooms(id),
    seller bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    buyer bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    item_code varchar(64) NOT NULL,
    currency varchar(16) NOT NULL CHECK (currency IN ('sc','diamond')),
    price bigint NOT NULL CHECK (price>0),
    expires_at bigint NOT NULL,
    accepted boolean NOT NULL DEFAULT false
);
INSERT INTO mafia.schema_versions(version) VALUES (3) ON CONFLICT DO NOTHING;
