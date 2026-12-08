-- The colour that marks an account in tables and charts: one of the named
-- account colours in docs/design/tokens.json (account-<name>).
ALTER TABLE accounts ADD COLUMN colour TEXT NOT NULL DEFAULT 'teal'
    CHECK (colour IN ('teal', 'amber', 'violet', 'green', 'rose', 'blue', 'ochre', 'jade', 'rust', 'plum'));

-- Existing accounts take the colours in order.
UPDATE accounts SET colour = CASE (SELECT count(*) FROM accounts a WHERE a.id < accounts.id) % 10
    WHEN 0 THEN 'teal' WHEN 1 THEN 'amber' WHEN 2 THEN 'violet' WHEN 3 THEN 'green' WHEN 4 THEN 'rose'
    WHEN 5 THEN 'blue' WHEN 6 THEN 'ochre' WHEN 7 THEN 'jade' WHEN 8 THEN 'rust' ELSE 'plum' END;
