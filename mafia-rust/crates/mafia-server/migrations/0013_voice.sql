CREATE TABLE IF NOT EXISTS mafia.voice_mutes (
 room_id bigint NOT NULL REFERENCES mafia.rooms(id),
 owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
 muted_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
 PRIMARY KEY(room_id,owner)
);
INSERT INTO mafia.schema_versions(version) VALUES(13) ON CONFLICT DO NOTHING;
