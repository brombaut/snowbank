# Demo data

`history.csv` is synthetic: two years of month-end balances for nine
made-up accounts, in the wide import layout (see `docs/IMPORT.md`).
TFSA, RRSP and FHSA have money-in columns; the brokerage has none (and
was checked quarterly), so its change shows as not split into money put
in and growth.

Load it into a server with an empty data folder with `scripts/demo.sh`.
The script also sets a profile and contribution room starting points.
