-- Snowbank schema v1. This schema is a documented contract: agents and
-- scripts may read it directly. All writes go through the server.

-- One row per account. kind: tfsa, rrsp, fhsa, non_registered, cash,
-- credit_card, loan. Liability balances are the amount owed.
CREATE TABLE accounts (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (name <> ''),
    kind TEXT NOT NULL CHECK (kind IN ('tfsa', 'rrsp', 'fhsa', 'non_registered', 'cash', 'credit_card', 'loan'))
);

-- A check-in: a date on which the user recorded some balances.
CREATE TABLE check_ins (
    id   INTEGER PRIMARY KEY,
    date TEXT NOT NULL -- YYYY-MM-DD
);

-- Balances recorded in a check-in, in integer cents. A check-in only
-- lists the accounts the user updated.
CREATE TABLE balances (
    check_in_id INTEGER NOT NULL REFERENCES check_ins (id),
    account_id  INTEGER NOT NULL REFERENCES accounts (id),
    cents       INTEGER NOT NULL,
    PRIMARY KEY (check_in_id, account_id)
);
