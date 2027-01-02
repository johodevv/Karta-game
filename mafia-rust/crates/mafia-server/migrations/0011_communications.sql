ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS bot_chat_allowed boolean NOT NULL DEFAULT false;
CREATE TABLE IF NOT EXISTS mafia.subscription_config(singleton boolean PRIMARY KEY DEFAULT true CHECK(singleton),revision bigint NOT NULL DEFAULT 0);
INSERT INTO mafia.subscription_config(singleton) VALUES(true) ON CONFLICT DO NOTHING;
CREATE TABLE IF NOT EXISTS mafia.required_channels(
 chat_id bigint PRIMARY KEY CHECK(chat_id<0),title varchar(128) NOT NULL,join_url varchar(512) NOT NULL,active boolean NOT NULL DEFAULT true
);
CREATE TABLE IF NOT EXISTS mafia.subscription_cache(owner bigint PRIMARY KEY REFERENCES mafia.profiles(telegram_id),revision bigint NOT NULL,verified_until bigint NOT NULL);
CREATE TABLE IF NOT EXISTS mafia.broadcasts(
 id bigserial PRIMARY KEY,created_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
 message varchar(3000) NOT NULL,audience varchar(16) NOT NULL CHECK(audience IN ('users','groups')),
 status varchar(16) NOT NULL DEFAULT 'draft' CHECK(status IN ('draft','queued','draining','sent','cancelled')),
 paused boolean NOT NULL DEFAULT false,cursor bigint NOT NULL DEFAULT 0,bot_id bigint,
 created_at timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE mafia.deliveries ADD COLUMN IF NOT EXISTS campaign_id bigint REFERENCES mafia.broadcasts(id);
INSERT INTO mafia.schema_versions(version) VALUES(11) ON CONFLICT DO NOTHING;
