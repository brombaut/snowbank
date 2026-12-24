-- Adds the pay import layout. SQLite can't change a CHECK constraint, so the
-- import_batches table is rebuilt (foreign keys are off while migrating).
CREATE TABLE import_batches_new (
    id          INTEGER PRIMARY KEY,
    imported_at TEXT NOT NULL, -- RFC 3339, local time
    name        TEXT NOT NULL, -- file name, as given
    layout      TEXT NOT NULL CHECK (layout IN ('wide', 'long', 'expenses', 'pay')) -- see docs/IMPORT.md
);
INSERT INTO import_batches_new (id, imported_at, name, layout) SELECT id, imported_at, name, layout FROM import_batches;
DROP TABLE import_batches;
ALTER TABLE import_batches_new RENAME TO import_batches;

-- One row per pay received, or other income. Pay never changes balances or
-- net worth, and never adds a contribution.
CREATE TABLE pay (
    id                     INTEGER PRIMARY KEY,
    date                   TEXT NOT NULL,                       -- YYYY-MM-DD, the day it was paid
    source                 TEXT NOT NULL CHECK (source <> ''),  -- employer, or where it came from
    -- pay: income from work, counted as gross pay and earned income.
    -- other: anything else received (a tax refund, a gift).
    kind                   TEXT NOT NULL CHECK (kind IN ('pay', 'other')),
    gross_cents            INTEGER NOT NULL,                    -- before deductions, without taxable benefits
    taxable_benefits_cents INTEGER NOT NULL DEFAULT 0,          -- taxed but not paid out (employer insurance premiums)
    pre_tax_cents          INTEGER NOT NULL DEFAULT 0,          -- deducted before tax (group RRSP, pension)
    taxes_cents            INTEGER NOT NULL DEFAULT 0,          -- income tax, QPP or CPP, EI, QPIP
    post_tax_cents         INTEGER NOT NULL DEFAULT 0,          -- deducted after tax (insurance)
    take_home_cents        INTEGER NOT NULL,                    -- the amount received
    import_batch_id        INTEGER REFERENCES import_batches (id)
);
CREATE INDEX pay_date ON pay (date);
