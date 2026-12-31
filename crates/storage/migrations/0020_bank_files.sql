-- Adds bank files: rows with only a date, an amount and the bank's label,
-- which the user sorts before they become expenses. SQLite can't change a
-- CHECK constraint, so the import_batches table is rebuilt (foreign keys are
-- off while migrating).
CREATE TABLE import_batches_new (
    id          INTEGER PRIMARY KEY,
    imported_at TEXT NOT NULL, -- RFC 3339, local time
    name        TEXT NOT NULL, -- file name, as given
    layout      TEXT NOT NULL CHECK (layout IN ('wide', 'long', 'expenses', 'pay', 'room', 'bank')), -- see docs/IMPORT.md
    open        INTEGER NOT NULL DEFAULT 0 CHECK (open IN (0, 1)) -- 1 for a bank file with rows still to sort
);
INSERT INTO import_batches_new (id, imported_at, name, layout) SELECT id, imported_at, name, layout FROM import_batches;
DROP TABLE import_batches;
ALTER TABLE import_batches_new RENAME TO import_batches;

-- One row per row of a bank file. Kept once saved or skipped, to recognize
-- the same row in a later file and to undo the import.
CREATE TABLE bank_rows (
    id              INTEGER PRIMARY KEY,
    import_batch_id INTEGER NOT NULL REFERENCES import_batches (id),
    date            TEXT NOT NULL,              -- YYYY-MM-DD
    cents           INTEGER NOT NULL,           -- money out; negative for money in
    label           TEXT NOT NULL,              -- the bank's description
    -- What the user chose: a category or a bill, or to leave the row out.
    category_id     INTEGER REFERENCES categories (id) ON DELETE SET NULL,
    bill_id         INTEGER REFERENCES bills (id) ON DELETE SET NULL,
    note            TEXT CHECK (note <> ''),
    account_id      INTEGER REFERENCES accounts (id),
    one_off         INTEGER NOT NULL DEFAULT 0 CHECK (one_off IN (0, 1)),
    skipped         INTEGER NOT NULL DEFAULT 0 CHECK (skipped IN (0, 1)),
    -- Set when saved: the expense it became, or the bill's expense it changed.
    saved           INTEGER NOT NULL DEFAULT 0 CHECK (saved IN (0, 1)),
    expense_id      INTEGER REFERENCES expenses (id) ON DELETE SET NULL,
    before          TEXT                        -- JSON: what a bill row changed, as it was, to undo it
);
CREATE INDEX bank_rows_import ON bank_rows (import_batch_id);
CREATE INDEX bank_rows_date ON bank_rows (date);

-- Which columns a bank's files use, by their header, to start from next time.
CREATE TABLE bank_columns (
    header  TEXT PRIMARY KEY,
    columns TEXT NOT NULL -- JSON
);

-- The bank's description, for an expense from a bank file.
ALTER TABLE expenses ADD COLUMN label TEXT;
