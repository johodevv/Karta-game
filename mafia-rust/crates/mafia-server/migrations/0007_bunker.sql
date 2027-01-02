ALTER TABLE mafia.rooms ADD COLUMN IF NOT EXISTS bunker_catalog jsonb;
INSERT INTO mafia.schema_versions(version) VALUES (7) ON CONFLICT DO NOTHING;
