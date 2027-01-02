CREATE TABLE IF NOT EXISTS mafia.feature_flags(
 code varchar(32) PRIMARY KEY,
 enabled boolean NOT NULL DEFAULT true,
 updated_by bigint REFERENCES mafia.profiles(telegram_id),
 updated_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO mafia.feature_flags(code) VALUES
 ('mafia'),('bunker'),('voice'),('text_chat'),('shop'),('roles'),('bonus'),
 ('transfers'),('gifts'),('vip'),('exchange'),('league'),('families'),('couples'),
 ('referrals'),('decorations'),('premium_groups'),('payments'),('broadcast'),('subscriptions')
 ON CONFLICT(code) DO NOTHING;
INSERT INTO mafia.schema_versions(version) VALUES(14) ON CONFLICT DO NOTHING;
