CREATE TABLE IF NOT EXISTS mafia.seasons (
    id bigserial PRIMARY KEY,
    name varchar(64) NOT NULL,
    starts_at bigint NOT NULL UNIQUE,
    ends_at bigint NOT NULL,
    active boolean NOT NULL DEFAULT true,
    CHECK(ends_at>starts_at)
);
CREATE UNIQUE INDEX IF NOT EXISTS mafia_one_active_season ON mafia.seasons(active) WHERE active;
CREATE TABLE IF NOT EXISTS mafia.families (
    id bigserial PRIMARY KEY,
    name varchar(32) NOT NULL,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    active boolean NOT NULL DEFAULT true,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS mafia_unique_family_name ON mafia.families(lower(name)) WHERE active;
CREATE TABLE IF NOT EXISTS mafia.family_members (
    owner bigint PRIMARY KEY REFERENCES mafia.profiles(telegram_id),
    family_id bigint NOT NULL REFERENCES mafia.families(id),
    joined_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS mafia_family_members_id ON mafia.family_members(family_id);
CREATE TABLE IF NOT EXISTS mafia.game_results (
    room_id bigint NOT NULL REFERENCES mafia.rooms(id),
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    mode varchar(16) NOT NULL CHECK(mode IN ('mafia','bunker')),
    won boolean NOT NULL,
    counted boolean NOT NULL,
    season_id bigint REFERENCES mafia.seasons(id),
    family_id bigint REFERENCES mafia.families(id),
    group_chat_id bigint,
    finished_at bigint NOT NULL,
    PRIMARY KEY(room_id,owner)
);
CREATE INDEX IF NOT EXISTS mafia_results_season ON mafia.game_results(season_id,owner) WHERE counted;
CREATE INDEX IF NOT EXISTS mafia_results_weekly ON mafia.game_results(finished_at,owner) WHERE counted;
CREATE TABLE IF NOT EXISTS mafia.weekly_payouts (
    week_start bigint NOT NULL,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    rank integer NOT NULL,
    amount bigint NOT NULL,
    PRIMARY KEY(week_start,owner),UNIQUE(week_start,rank)
);
CREATE TABLE IF NOT EXISTS mafia.decoration_unlocks (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    code varchar(32) NOT NULL,
    PRIMARY KEY(owner,code)
);
CREATE TABLE IF NOT EXISTS mafia.couples (
    id bigserial PRIMARY KEY,
    first_owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    second_owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    created_at timestamptz NOT NULL DEFAULT now(),
    ended_at timestamptz,
    CHECK(first_owner<second_owner)
);
CREATE TABLE IF NOT EXISTS mafia.couple_members (
    owner bigint PRIMARY KEY REFERENCES mafia.profiles(telegram_id),
    couple_id bigint NOT NULL REFERENCES mafia.couples(id)
);
CREATE TABLE IF NOT EXISTS mafia.couple_requests (
    id bigserial PRIMARY KEY,
    sender bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    recipient bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    status varchar(16) NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','accepted','cancelled','declined')),
    expires_at bigint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK(sender<>recipient)
);
CREATE UNIQUE INDEX IF NOT EXISTS mafia_one_pending_couple_request ON mafia.couple_requests(sender,recipient) WHERE status='pending';
CREATE TABLE IF NOT EXISTS mafia.couple_searches (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    day date NOT NULL,
    searches integer NOT NULL DEFAULT 0 CHECK(searches>=0),
    PRIMARY KEY(owner,day)
);
CREATE TABLE IF NOT EXISTS mafia.couple_candidates (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    target bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    expires_at bigint NOT NULL,
    PRIMARY KEY(owner,target),CHECK(owner<>target)
);
INSERT INTO mafia.schema_versions(version) VALUES (6) ON CONFLICT DO NOTHING;
