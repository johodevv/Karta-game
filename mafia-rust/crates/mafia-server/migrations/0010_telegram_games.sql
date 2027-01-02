ALTER TABLE mafia.rooms ADD COLUMN IF NOT EXISTS group_chat_id bigint REFERENCES mafia.groups(chat_id);
ALTER TABLE mafia.rooms ADD COLUMN IF NOT EXISTS telegram_bot_id bigint;
ALTER TABLE mafia.rooms ADD COLUMN IF NOT EXISTS reward_multiplier integer NOT NULL DEFAULT 1 CHECK(reward_multiplier IN (1,2));
CREATE UNIQUE INDEX IF NOT EXISTS mafia_one_running_group_room ON mafia.rooms(group_chat_id) WHERE group_chat_id IS NOT NULL AND phase NOT IN ('finished','cancelled');
ALTER TABLE mafia.groups ADD COLUMN IF NOT EXISTS mafia_capacity integer NOT NULL DEFAULT 12 CHECK(mafia_capacity BETWEEN 5 AND 25);
ALTER TABLE mafia.groups ADD COLUMN IF NOT EXISTS bunker_capacity integer NOT NULL DEFAULT 12 CHECK(bunker_capacity BETWEEN 4 AND 17);
CREATE TABLE IF NOT EXISTS mafia.deliveries (
 id bigserial PRIMARY KEY,
 bot_id bigint NOT NULL CHECK(bot_id>0),
 event_key varchar(200) NOT NULL,
 chat_id bigint NOT NULL,
 payload jsonb NOT NULL,
 delivered_at timestamptz,
 failed_at timestamptz,
 attempts integer NOT NULL DEFAULT 0,
 retry_at timestamptz NOT NULL DEFAULT now(),
 UNIQUE(bot_id,event_key)
);
CREATE INDEX IF NOT EXISTS mafia_deliveries_due ON mafia.deliveries(bot_id,retry_at,id) WHERE delivered_at IS NULL AND failed_at IS NULL;
INSERT INTO mafia.schema_versions(version) VALUES (10) ON CONFLICT DO NOTHING;
