-- The user's share of an account, in percent (100 unless joint). Balances
-- are stored for the whole account; net worth counts the share.
ALTER TABLE accounts ADD COLUMN share_pct INTEGER NOT NULL DEFAULT 100
    CHECK (share_pct BETWEEN 1 AND 100);

-- Money moved in or out of an account since its previous check-in,
-- recorded with that account's balance in a check-in. cents is positive.
--   contribution / withdrawal: money put in or taken out.
--   transfer_in / transfer_out: moved directly from or to another
--   registered account; counterpart_account_id names it when it is
--   tracked in Snowbank.
CREATE TABLE movements (
    id                     INTEGER PRIMARY KEY,
    check_in_id            INTEGER NOT NULL,
    account_id             INTEGER NOT NULL,
    kind                   TEXT NOT NULL CHECK (kind IN ('contribution', 'withdrawal', 'transfer_in', 'transfer_out')),
    cents                  INTEGER NOT NULL CHECK (cents > 0),
    counterpart_account_id INTEGER REFERENCES accounts (id),
    FOREIGN KEY (check_in_id, account_id) REFERENCES balances (check_in_id, account_id)
);
