-- The user's profile: one row.
CREATE TABLE profile (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    birth_year      INTEGER,
    province        TEXT NOT NULL DEFAULT 'QC', -- two-letter code
    first_fhsa_year INTEGER                     -- year the first FHSA was opened
);
INSERT INTO profile (id) VALUES (1);

-- Contribution room starting points, copied from CRA (My Account or a Notice
-- of Assessment). The latest per pool (by year, then id) is the one used.
CREATE TABLE room_starts (
    id                             INTEGER PRIMARY KEY,
    pool                           TEXT NOT NULL CHECK (pool IN ('tfsa', 'rrsp', 'fhsa')),
    -- TFSA: room on 1 January of this year. RRSP: deduction limit for this
    -- year, from the previous year's NOA. FHSA: participation room for this year.
    year                           INTEGER NOT NULL,
    room_cents                     INTEGER NOT NULL,
    unused_cents                   INTEGER NOT NULL DEFAULT 0, -- RRSP: unused contributions on the NOA
    lifetime_before_cents          INTEGER NOT NULL DEFAULT 0, -- FHSA: contributions before `year`
    unrecorded_contributions_cents INTEGER NOT NULL DEFAULT 0, -- made since, not recorded in Snowbank
    unrecorded_withdrawals_cents   INTEGER NOT NULL DEFAULT 0, -- TFSA: made since, not recorded in Snowbank
    source                         TEXT NOT NULL CHECK (source IN ('my_account', 'noa', 'manual')),
    entered_on                     TEXT NOT NULL               -- YYYY-MM-DD
);
