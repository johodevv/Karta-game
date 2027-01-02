CREATE TABLE IF NOT EXISTS mafia.administrators (
    owner bigint PRIMARY KEY CHECK(owner>0),
    enabled boolean NOT NULL DEFAULT true,
    permissions text[] NOT NULL DEFAULT '{}',
    updated_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mafia.admin_audit (
    id bigserial PRIMARY KEY,
    actor bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    request_key varchar(96) NOT NULL,
    action varchar(64) NOT NULL,
    reason varchar(500) NOT NULL,
    payload jsonb NOT NULL,
    result jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(actor,request_key)
);
CREATE OR REPLACE FUNCTION mafia.protect_admin_audit() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN RAISE EXCEPTION 'administration audit is append only'; END $$;
DO $$ BEGIN
    IF NOT EXISTS(SELECT 1 FROM pg_trigger WHERE tgname='mafia_immutable_admin_audit' AND tgrelid='mafia.admin_audit'::regclass) THEN
        CREATE TRIGGER mafia_immutable_admin_audit BEFORE UPDATE OR DELETE ON mafia.admin_audit FOR EACH ROW EXECUTE FUNCTION mafia.protect_admin_audit();
    END IF;
END $$;
CREATE TABLE IF NOT EXISTS mafia.app_settings (
    key varchar(64) PRIMARY KEY,
    value jsonb NOT NULL,
    updated_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mafia.shop_overrides (
    code varchar(64) PRIMARY KEY,
    price bigint NOT NULL CHECK(price BETWEEN 1 AND 1000000000),
    enabled boolean NOT NULL DEFAULT true,
    updated_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    updated_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO mafia.schema_versions(version) VALUES (4) ON CONFLICT DO NOTHING;
