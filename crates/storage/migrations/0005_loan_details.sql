-- Details of a loan account, for its payoff date.
CREATE TABLE loan_details (
    account_id    INTEGER PRIMARY KEY REFERENCES accounts (id),
    rate_pct      TEXT NOT NULL,    -- nominal annual rate, percent, as a decimal string
    payment_cents INTEGER NOT NULL CHECK (payment_cents > 0), -- per period, whole loan
    frequency     TEXT NOT NULL CHECK (frequency IN ('monthly', 'semi_monthly', 'biweekly', 'weekly')),
    compounding   TEXT NOT NULL CHECK (compounding IN ('semi_annual', 'monthly'))
);
