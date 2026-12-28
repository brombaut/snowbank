-- A cost that comes back every so many months: rent, insurance, a
-- subscription. On its date it is recorded as an expense, for the user to
-- confirm or edit.
CREATE TABLE bills (
    id          INTEGER PRIMARY KEY,
    category_id INTEGER NOT NULL REFERENCES categories (id),
    note        TEXT CHECK (note <> ''),
    account_id  INTEGER REFERENCES accounts (id),            -- account it is paid from, if recorded
    cents       INTEGER NOT NULL CHECK (cents > 0),          -- the amount last confirmed
    months      INTEGER NOT NULL CHECK (months BETWEEN 1 AND 12), -- from one to the next
    start       TEXT NOT NULL,                               -- YYYY-MM-DD; later dates keep its day of the month
    next        TEXT NOT NULL                                -- the next date to record
);

-- The bill an expense was recorded for, if any. confirmed = 0 until the user
-- confirms or edits an expense that a bill filled in.
ALTER TABLE expenses ADD COLUMN bill_id INTEGER REFERENCES bills (id);
ALTER TABLE expenses ADD COLUMN confirmed INTEGER NOT NULL DEFAULT 1 CHECK (confirmed IN (0, 1));
CREATE INDEX expenses_bill ON expenses (bill_id);
