-- Expense categories, in two levels: a group (Food) and a category in it
-- (Groceries). A group is only a name: it exists while a category uses it.
CREATE TABLE categories (
    id         INTEGER PRIMARY KEY,
    group_name TEXT NOT NULL CHECK (group_name <> ''),
    name       TEXT NOT NULL CHECK (name <> ''),
    -- 1 for a cost that stays about the same each month (rent, insurance),
    -- 0 for one that varies (groceries).
    fixed      INTEGER NOT NULL DEFAULT 0 CHECK (fixed IN (0, 1)),
    UNIQUE (group_name COLLATE NOCASE, name COLLATE NOCASE)
);

-- One row per expense. Expenses never change balances or net worth.
CREATE TABLE expenses (
    id          INTEGER PRIMARY KEY,
    date        TEXT NOT NULL,                               -- YYYY-MM-DD
    cents       INTEGER NOT NULL,                            -- the user's cost; negative for a refund
    category_id INTEGER NOT NULL REFERENCES categories (id),
    note        TEXT CHECK (note <> ''),
    account_id  INTEGER REFERENCES accounts (id)             -- account it was paid from, if recorded
);
CREATE INDEX expenses_date ON expenses (date);
CREATE INDEX expenses_category ON expenses (category_id);

-- The starting set. All of it can be renamed, moved or deleted.
INSERT INTO categories (group_name, name, fixed) VALUES
    ('Home', 'Rent or mortgage', 1),
    ('Home', 'Property tax', 1),
    ('Home', 'Condo fees', 1),
    ('Home', 'Home insurance', 1),
    ('Home', 'Electricity and heating', 1),
    ('Home', 'Internet', 1),
    ('Home', 'Phone', 1),
    ('Home', 'Furniture', 0),
    ('Home', 'Supplies', 0),
    ('Home', 'Repairs', 0),
    ('Food', 'Groceries', 0),
    ('Food', 'Restaurants', 0),
    ('Food', 'Alcohol', 0),
    ('Transport', 'Car payment', 1),
    ('Transport', 'Car insurance', 1),
    ('Transport', 'Gas', 0),
    ('Transport', 'Car maintenance', 0),
    ('Transport', 'Parking', 0),
    ('Transport', 'Public transit', 0),
    ('Transport', 'Taxi', 0),
    ('Health', 'Pharmacy', 0),
    ('Health', 'Dental and vision', 0),
    ('Health', 'Medical', 0),
    ('Health', 'Gym', 1),
    ('Personal', 'Clothes', 0),
    ('Personal', 'Personal care', 0),
    ('Personal', 'Education', 0),
    ('Family', 'Child care', 1),
    ('Family', 'Children', 0),
    ('Family', 'Pets', 0),
    ('Leisure', 'Subscriptions', 1),
    ('Leisure', 'Activities and events', 0),
    ('Leisure', 'Hobbies', 0),
    ('Travel', 'Flights and trains', 0),
    ('Travel', 'Hotels', 0),
    ('Travel', 'Other travel', 0),
    ('Other', 'Gifts', 0),
    ('Other', 'Donations', 0),
    ('Other', 'Bank fees', 0),
    ('Other', 'Other', 0);
