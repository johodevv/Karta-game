CREATE TABLE IF NOT EXISTS mafia.chat_mutes(
 room_id bigint NOT NULL REFERENCES mafia.rooms(id),owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
 muted_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),PRIMARY KEY(room_id,owner)
);
CREATE TABLE IF NOT EXISTS mafia.room_messages(
 id bigserial PRIMARY KEY,room_id bigint NOT NULL REFERENCES mafia.rooms(id),
 owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),request_key varchar(96) NOT NULL,
 body varchar(1000) NOT NULL,channel smallint NOT NULL CHECK(channel IN (1,2)),
 audience bigint[] NOT NULL,created_at bigint NOT NULL,deleted boolean NOT NULL DEFAULT false,
 UNIQUE(owner,request_key)
);
CREATE INDEX IF NOT EXISTS mafia_room_messages_recent ON mafia.room_messages(room_id,id DESC);
INSERT INTO mafia.schema_versions(version) VALUES(15) ON CONFLICT DO NOTHING;
