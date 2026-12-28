-- 1 for a cost outside a normal month (a car repair, a trip): counted in what
-- was spent, left out of averages and comparisons.
ALTER TABLE expenses ADD COLUMN one_off INTEGER NOT NULL DEFAULT 0 CHECK (one_off IN (0, 1));
