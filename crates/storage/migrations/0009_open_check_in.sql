-- The day money moved, when it was entered during the month; NULL means the
-- check-in's date. Contribution room counts a movement in the year of this date.
ALTER TABLE movements ADD COLUMN date TEXT; -- YYYY-MM-DD

-- From 0009, counterpart_account_id may also be set on a contribution or a
-- withdrawal: the cash account the money came from or went to. It is a note;
-- that account's own balance already shows the money leaving or arriving.

-- The open check-in: the month's draft, saved as the user enters it and
-- turned into a check-in when finished. One row at most. body is the draft
-- as the API gives it (GET /api/check-ins/draft), in JSON.
CREATE TABLE check_in_draft (
    id   INTEGER PRIMARY KEY CHECK (id = 1),
    body TEXT NOT NULL
);
