-- Adds the property account kind. SQLite can't change a CHECK constraint,
-- so the accounts table is rebuilt (foreign keys are off while migrating).
CREATE TABLE accounts_new (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL CHECK (name <> ''),
    kind      TEXT NOT NULL CHECK (kind IN ('tfsa', 'rrsp', 'fhsa', 'non_registered', 'cash', 'property', 'credit_card', 'loan')),
    share_pct INTEGER NOT NULL DEFAULT 100 CHECK (share_pct BETWEEN 1 AND 100)
);
INSERT INTO accounts_new (id, name, kind, share_pct) SELECT id, name, kind, share_pct FROM accounts;
DROP TABLE accounts;
ALTER TABLE accounts_new RENAME TO accounts;

-- One row per history import. Its check-ins name it, so the import can be
-- undone as a whole. layout: wide or long (see docs/IMPORT.md).
CREATE TABLE import_batches (
    id          INTEGER PRIMARY KEY,
    imported_at TEXT NOT NULL, -- RFC 3339, local time
    name        TEXT NOT NULL, -- file name, as given
    layout      TEXT NOT NULL CHECK (layout IN ('wide', 'long'))
);
ALTER TABLE check_ins ADD COLUMN import_batch_id INTEGER REFERENCES import_batches (id);

-- 0 when a balance came without money in/out data (imported history with no
-- in/out columns): the change up to it can't be split into put in and growth.
ALTER TABLE balances ADD COLUMN movements_recorded INTEGER NOT NULL DEFAULT 1
    CHECK (movements_recorded IN (0, 1));
