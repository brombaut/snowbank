-- Earned income by calendar year, for new RRSP room the next January.
CREATE TABLE earned_income (
    year  INTEGER PRIMARY KEY,
    cents INTEGER NOT NULL CHECK (cents >= 0)
);
