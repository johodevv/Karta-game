ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS is_virtual boolean NOT NULL DEFAULT false;
ALTER TABLE mafia.rooms ADD COLUMN IF NOT EXISTS practice boolean NOT NULL DEFAULT false;
CREATE SEQUENCE IF NOT EXISTS mafia.virtual_player_ids START WITH 4000000000000000 MAXVALUE 4499999999999999;
CREATE TABLE IF NOT EXISTS mafia.robot_turns(
 room_id bigint NOT NULL REFERENCES mafia.rooms(id),owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
 revision bigint NOT NULL,PRIMARY KEY(room_id,owner,revision)
);
INSERT INTO mafia.feature_flags(code) VALUES('virtual_players') ON CONFLICT DO NOTHING;
INSERT INTO mafia.schema_versions(version) VALUES(16) ON CONFLICT DO NOTHING;
