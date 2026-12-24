-- Adds the expenses import layout. SQLite can't change a CHECK constraint, so
-- the import_batches table is rebuilt (foreign keys are off while migrating).
CREATE TABLE import_batches_new (
    id          INTEGER PRIMARY KEY,
    imported_at TEXT NOT NULL, -- RFC 3339, local time
    name        TEXT NOT NULL, -- file name, as given
    layout      TEXT NOT NULL CHECK (layout IN ('wide', 'long', 'expenses')) -- see docs/IMPORT.md
);
INSERT INTO import_batches_new (id, imported_at, name, layout) SELECT id, imported_at, name, layout FROM import_batches;
DROP TABLE import_batches;
ALTER TABLE import_batches_new RENAME TO import_batches;

-- The import an expense or a category came from. Undoing the import deletes
-- its expenses, and those of its categories no other expense uses.
ALTER TABLE expenses ADD COLUMN import_batch_id INTEGER REFERENCES import_batches (id);
ALTER TABLE categories ADD COLUMN import_batch_id INTEGER REFERENCES import_batches (id);
CREATE INDEX expenses_import ON expenses (import_batch_id);
