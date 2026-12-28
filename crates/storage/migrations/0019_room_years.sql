-- Adds the room import layout. SQLite can't change a CHECK constraint, so the
-- import_batches table is rebuilt (foreign keys are off while migrating).
CREATE TABLE import_batches_new (
    id          INTEGER PRIMARY KEY,
    imported_at TEXT NOT NULL, -- RFC 3339, local time
    name        TEXT NOT NULL, -- file name, as given
    layout      TEXT NOT NULL CHECK (layout IN ('wide', 'long', 'expenses', 'pay', 'room')) -- see docs/IMPORT.md
);
INSERT INTO import_batches_new (id, imported_at, name, layout) SELECT id, imported_at, name, layout FROM import_batches;
DROP TABLE import_batches;
ALTER TABLE import_batches_new RENAME TO import_batches;

-- Contribution room in years before the starting points in room_starts, as
-- the user's own records have it. Shown as history; today's room never uses it.
CREATE TABLE room_years (
    pool                TEXT NOT NULL CHECK (pool IN ('tfsa', 'rrsp', 'fhsa')),
    year                INTEGER NOT NULL,
    room_cents          INTEGER NOT NULL, -- for the whole year, before its contributions
    contributions_cents INTEGER NOT NULL, -- counted against that room
    import_batch_id     INTEGER REFERENCES import_batches (id),
    PRIMARY KEY (pool, year)
);
