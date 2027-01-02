ALTER TABLE mafia.payment_orders ADD COLUMN IF NOT EXISTS invoice_url text;
CREATE TABLE IF NOT EXISTS mafia.payment_rejections (
    id bigserial PRIMARY KEY,
    payer bigint NOT NULL,
    receipt jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO mafia.schema_versions(version) VALUES (5) ON CONFLICT DO NOTHING;
