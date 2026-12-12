-- Account colours become a grid: ten families, four shades each (red-1 to
-- brown-4, light to dark; docs/design/tokens.json). The list of names lives
-- in the app, so the table is rebuilt without the old CHECK (foreign keys
-- are off while migrating), and each old colour takes its nearest shade.
CREATE TABLE accounts_new (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL CHECK (name <> ''),
    kind      TEXT NOT NULL CHECK (kind IN ('tfsa', 'rrsp', 'fhsa', 'non_registered', 'cash', 'property', 'credit_card', 'loan')),
    share_pct INTEGER NOT NULL DEFAULT 100 CHECK (share_pct BETWEEN 1 AND 100),
    colour    TEXT NOT NULL CHECK (colour GLOB '[a-z]*-[1-4]')
);
INSERT INTO accounts_new (id, name, kind, share_pct, colour)
    SELECT id, name, kind, share_pct, CASE colour WHEN 'teal' THEN 'teal-3' WHEN 'amber' THEN 'orange-3' WHEN 'violet' THEN 'indigo-3' WHEN 'green' THEN 'green-2' WHEN 'rose' THEN 'pink-3' WHEN 'blue' THEN 'blue-3' WHEN 'ochre' THEN 'yellow-3' WHEN 'jade' THEN 'teal-2' WHEN 'rust' THEN 'red-3' WHEN 'plum' THEN 'purple-3' END FROM accounts;
DROP TABLE accounts;
ALTER TABLE accounts_new RENAME TO accounts;
