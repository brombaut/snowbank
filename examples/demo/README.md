# Demo data

Everything here is synthetic.

- `history.csv`: month-end balances from January 2019 to December 2026 for
  nine made-up accounts, in the wide import layout (see `docs/IMPORT.md`).
  Every investment, registered and property account has a money-in column,
  so each change is split into money put in and market growth.
- `expenses.csv` and `pay.csv`: everyday expenses and pay for 2025 and
  2026, in the expenses and pay import layouts.

Load them into a server with an empty data folder with `scripts/demo.sh`.
The script also sets a profile, contribution room starting points and
projection assumptions.
