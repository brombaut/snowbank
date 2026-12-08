-- 1 for a contribution made by an employer (to a group RRSP, say). It uses
-- the employee's room like any contribution, and counts as savings.
ALTER TABLE movements ADD COLUMN employer INTEGER NOT NULL DEFAULT 0 CHECK (employer IN (0, 1));
