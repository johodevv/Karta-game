CREATE TABLE yandex_profiles (player_id bigint PRIMARY KEY REFERENCES players(id), name text NOT NULL CHECK (char_length(name) BETWEEN 2 AND 24));
