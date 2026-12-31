BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS public_catalog (
    source TEXT PRIMARY KEY NOT NULL,
    payload TEXT NOT NULL CHECK(json_valid(payload))
);
PRAGMA user_version = 1;
COMMIT;
