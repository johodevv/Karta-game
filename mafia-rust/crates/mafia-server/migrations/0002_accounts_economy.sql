ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS telegram_username varchar(64);
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS custom_name boolean NOT NULL DEFAULT false;
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS active boolean NOT NULL DEFAULT true;
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS xp bigint NOT NULL DEFAULT 0 CHECK (xp>=0);
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS honor bigint NOT NULL DEFAULT 0 CHECK (honor>=0);
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS vip_until bigint NOT NULL DEFAULT 0;
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS vip_permanent boolean NOT NULL DEFAULT false;
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS referrer_id bigint REFERENCES mafia.profiles(telegram_id);
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS couple_opt_in boolean NOT NULL DEFAULT false;
ALTER TABLE mafia.profiles ADD COLUMN IF NOT EXISTS selected_decoration varchar(32) NOT NULL DEFAULT 'ordinary';
CREATE INDEX IF NOT EXISTS mafia_profile_username ON mafia.profiles(lower(telegram_username));
CREATE TABLE IF NOT EXISTS mafia.sessions (
    token_hash char(64) PRIMARY KEY,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    expires_at bigint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS mafia_sessions_expiry ON mafia.sessions(expires_at);
CREATE TABLE IF NOT EXISTS mafia.accounts (
    account_key varchar(96) PRIMARY KEY,
    owner bigint REFERENCES mafia.profiles(telegram_id),
    currency varchar(16) NOT NULL CHECK (currency IN ('sc','diamond')),
    balance bigint NOT NULL DEFAULT 0,
    CHECK (owner IS NULL OR balance BETWEEN 0 AND 9000000000000000),
    UNIQUE(owner,currency)
);
CREATE TABLE IF NOT EXISTS mafia.operations (
    id varchar(160) PRIMARY KEY,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    request_key varchar(96) NOT NULL,
    kind varchar(40) NOT NULL,
    payload jsonb NOT NULL,
    result jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(owner,request_key)
);
CREATE TABLE IF NOT EXISTS mafia.ledger (
    id bigserial PRIMARY KEY,
    operation_id varchar(160) NOT NULL REFERENCES mafia.operations(id),
    account_key varchar(96) NOT NULL REFERENCES mafia.accounts(account_key),
    currency varchar(16) NOT NULL CHECK (currency IN ('sc','diamond')),
    delta bigint NOT NULL CHECK (delta<>0),
    balance_after bigint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(operation_id,account_key)
);
CREATE INDEX IF NOT EXISTS mafia_ledger_account ON mafia.ledger(account_key,id DESC);
CREATE OR REPLACE FUNCTION mafia.check_balanced_operation() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM mafia.ledger WHERE operation_id=NEW.operation_id GROUP BY currency HAVING sum(delta)<>0) THEN
        RAISE EXCEPTION 'unbalanced virtual currency operation';
    END IF;
    RETURN NULL;
END $$;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_trigger WHERE tgname='mafia_balanced_ledger' AND tgrelid='mafia.ledger'::regclass) THEN
        CREATE CONSTRAINT TRIGGER mafia_balanced_ledger AFTER INSERT OR UPDATE ON mafia.ledger
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION mafia.check_balanced_operation();
    END IF;
END $$;
CREATE TABLE IF NOT EXISTS mafia.inventory (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    item_code varchar(64) NOT NULL,
    quantity integer NOT NULL DEFAULT 0 CHECK (quantity BETWEEN 0 AND 10000),
    PRIMARY KEY(owner,item_code)
);
CREATE TABLE IF NOT EXISTS mafia.claims (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    kind varchar(64) NOT NULL,
    period varchar(64) NOT NULL,
    operation_id varchar(160) NOT NULL REFERENCES mafia.operations(id),
    PRIMARY KEY(owner,kind,period)
);
CREATE TABLE IF NOT EXISTS mafia.achievements (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    code varchar(64) NOT NULL,
    unlocked_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY(owner,code)
);
CREATE TABLE IF NOT EXISTS mafia.stat_totals (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    mode varchar(24) NOT NULL CHECK (mode IN ('mafia','bunker')),
    played bigint NOT NULL DEFAULT 0 CHECK (played>=0),
    won bigint NOT NULL DEFAULT 0 CHECK (won BETWEEN 0 AND played),
    streak integer NOT NULL DEFAULT 0 CHECK (streak>=0),
    best_streak integer NOT NULL DEFAULT 0 CHECK (best_streak>=0),
    PRIMARY KEY(owner,mode)
);
CREATE TABLE IF NOT EXISTS mafia.role_stats (
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    role_code varchar(64) NOT NULL,
    played integer NOT NULL DEFAULT 0 CHECK (played>=0),
    PRIMARY KEY(owner,role_code)
);
CREATE TABLE IF NOT EXISTS mafia.payment_orders (
    id varchar(64) PRIMARY KEY,
    owner bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    product_code varchar(64) NOT NULL,
    stars integer NOT NULL CHECK (stars>0),
    reward_currency varchar(16) NOT NULL CHECK (reward_currency IN ('sc','diamond')),
    reward_amount bigint NOT NULL CHECK (reward_amount>0),
    telegram_charge_id varchar(256) UNIQUE,
    status varchar(16) NOT NULL DEFAULT 'created' CHECK (status IN ('created','paid','refunded')),
    created_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO mafia.schema_versions(version) VALUES (2) ON CONFLICT DO NOTHING;
