-- How many years the investing pace projection runs; NULL means the default (5).
ALTER TABLE pace_assumptions ADD COLUMN years INTEGER CHECK (years BETWEEN 1 AND 60);
