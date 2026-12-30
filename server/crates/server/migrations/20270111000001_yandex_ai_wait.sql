CREATE TABLE yandex_ai_settings (id integer PRIMARY KEY CHECK (id = 1), seconds integer NOT NULL DEFAULT 30 CHECK (seconds = 0 OR seconds BETWEEN 5 AND 600));
