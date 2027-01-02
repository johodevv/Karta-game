CREATE TABLE IF NOT EXISTS mafia.groups (
    chat_id bigint PRIMARY KEY CHECK(chat_id<0),
    title varchar(128) NOT NULL,
    active boolean NOT NULL DEFAULT true,
    premium_until bigint NOT NULL DEFAULT 0,
    settings jsonb NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mafia.group_admins (
    chat_id bigint NOT NULL REFERENCES mafia.groups(chat_id),
    owner bigint NOT NULL CHECK(owner>0),
    verified_at bigint NOT NULL,
    PRIMARY KEY(chat_id,owner)
);
INSERT INTO mafia.schema_versions(version) VALUES (9) ON CONFLICT DO NOTHING;
