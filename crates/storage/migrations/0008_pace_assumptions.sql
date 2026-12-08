-- The savings pace assumptions the user edited: one row. NULL means the
-- default (the guidelines' return for the mix, Snowbank's fee, the
-- guidelines' inflation, the 12-month average saved).
CREATE TABLE pace_assumptions (
    id                    INTEGER PRIMARY KEY CHECK (id = 1),
    mix                   TEXT CHECK (mix IN ('conservative', 'balanced', 'growth', 'all_equity')),
    return_pct            TEXT, -- decimal, percent a year, before fees
    fees_pct              TEXT, -- decimal, percent a year
    inflation_pct         TEXT, -- decimal, percent a year
    monthly_savings_cents INTEGER
);
INSERT INTO pace_assumptions (id) VALUES (1);
