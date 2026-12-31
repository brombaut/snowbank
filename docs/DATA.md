# Your data

Everything Snowbank records lives in one folder on your computer. This
page describes that folder, the database inside it, backups and restore,
and export. Scripts and AI agents can rely on it.

## The data folder

Default: `~/.local/share/snowbank`. Choose another on the first-run screen
(remembered in `~/.config/snowbank/config.json`), or set `SNOWBANK_DATA`,
which wins over both.

| File | What it is |
|---|---|
| `snowbank.sqlite` (and `-wal`, `-shm` while running) | The database: every recorded fact |
| `.lock` | Held by the running server, so a second one can't open the folder |
| `backups/` | Backups (set `SNOWBANK_BACKUPS` to put them elsewhere) |

Keep the data folder out of synced folders (Dropbox, Drive, Syncthing):
a sync tool copying the database while it is being written can corrupt it.
Snowbank warns if the folder looks synced. The backups folder can be
synced: backups are finished files that never change.

## The database

One SQLite file. It stores only what you recorded; every figure (net
worth, change, savings, room, payoff dates) is calculated from it on
request. The schema is a documented contract: the migrations in
[`crates/storage/migrations/`](../crates/storage/migrations/) create it,
with a comment on every table and column. Its format version is SQLite's
`user_version` (currently 20).

| Table | One row per |
|---|---|
| `accounts` | Account: name, kind, your share in percent, colour |
| `check_ins` | Check-in: a date, and the import it came from, if any |
| `balances` | Balance recorded in a check-in, in cents, for the whole account; `movements_recorded = 0` for imported history without money in/out |
| `movements` | Money moved in a check-in: contribution (`employer = 1` when the employer made it), withdrawal, or direct transfer in/out (with the other account); the day it moved; for a contribution or withdrawal, the account the money came from or went to |
| `check_in_draft` | The open check-in: the month's balances and money moved entered so far, as JSON (one row at most) |
| `import_batches` | History import, of check-ins, expenses, pay or a bank file, so it can be undone; `open = 1` for a bank file with rows still to sort |
| `bank_rows` | Row of a bank file: date, amount, the bank's label, what the user chose for it, and once saved, the expense it became. Kept to recognize the same row in a later file |
| `bank_columns` | The columns last picked for bank files with a given header |
| `profile` | Birth year, province, year the first FHSA was opened (one row) |
| `room_starts` | Contribution room starting point for a pool: room on 1 January of a year |
| `earned_income` | Earned income by calendar year, for new RRSP room the next January |
| `loan_details` | A loan's rate, payment, frequency and compounding |
| `pace_assumptions` | Investing pace assumptions the user edited, including how many years the projection runs (one row; empty means the default) |
| `categories` | Expense category: its group, name, whether it is fixed or variable, and the import it came from, if any. A new database starts with a default set |
| `expenses` | Expense: date, amount, category, and optionally a note, the account it was paid from, the import it came from, and the bill it was recorded for; `confirmed = 0` for one a bill filled in, until the user confirms or edits it; `one_off = 1` for a cost outside a normal month, left out of averages and comparisons; `label` is the bank's description, for one from a bank file |
| `bills` | Recurring bill: category, note, account, the amount last confirmed, how many months apart, and the next date to record |
| `pay` | Pay received, or other income: date, source, gross, taxable benefits, deductions, taxes, take-home, and the import it came from, if any |

- Amounts are integer cents. Liabilities are the amount owed, as a positive number. A refund is a negative expense.
- Expenses and pay never change balances or net worth, even with an account.
- Dates are `YYYY-MM-DD` text.
- An account's balance on any date is its latest recorded balance on or before that date.

**Reading:** open the file read-only from any tool, for example
`sqlite3 'file:snowbank.sqlite?mode=ro'`, or ask the API.
**Writing:** always through the API, never into the file: the server holds
the lock, checks every change, and keeps backups.

## Backups

The server copies the database into `backups/` every time it starts (so
before any format upgrade) and before the first change of each day, and
keeps the 20 most recent
(`snowbank-<date>-<time>.sqlite`). The sidebar shows when the last one
was taken.

## Restoring a backup

1. Stop the Snowbank server.
2. In the data folder, move `snowbank.sqlite` (and any `snowbank.sqlite-wal`
   and `snowbank.sqlite-shm`) somewhere safe.
3. Copy the backup you want into the data folder as `snowbank.sqlite`.
4. Start the server. If the backup is from an older version, it is
   upgraded on start (after a backup of its own).

To move to a new computer, copy the data folder (or a backup, as above)
there and point `SNOWBANK_DATA` at it.

## Export

- **Everything, as JSON:** on the Import & export screen, or
  `GET /api/export`. Profile, accounts, check-ins with their balances and
  money moved, imports, room starting points, loan details,
  investing pace assumptions, expense categories, expenses, recurring bills and pay.
- **Balances and money moved, as CSV:** on the Import & export screen, or
  `GET /api/export/records.csv`. One row per balance or amount moved, in
  the long import layout ([`IMPORT.md`](IMPORT.md)), so it imports back as is.
- **Expenses, as CSV:** on the Import & export screen, or
  `GET /api/export/expenses.csv`. One row per expense, in the expenses
  import layout.
- **Pay, as CSV:** on the Import & export screen, or
  `GET /api/export/pay.csv`. One row per pay, in the pay import layout.

## API

The API description is [`openapi.json`](openapi.json), also served at
`/api/openapi.json`. The web UI uses only this API, so anything on screen
can be done by a script or agent.
