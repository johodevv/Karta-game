CREATE TABLE IF NOT EXISTS mafia.delivery_cooldowns (
 bot_id bigint PRIMARY KEY CHECK(bot_id > 0),
 retry_at timestamptz NOT NULL
);
INSERT INTO mafia.schema_versions(version) VALUES(12) ON CONFLICT DO NOTHING;
