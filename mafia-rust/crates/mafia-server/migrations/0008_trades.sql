ALTER TABLE mafia.trade_offers ADD COLUMN IF NOT EXISTS declined boolean NOT NULL DEFAULT false;
INSERT INTO mafia.schema_versions(version) VALUES (8) ON CONFLICT DO NOTHING;
