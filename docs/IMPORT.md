# Importing history

Snowbank imports past balances from a CSV file in one of two layouts
(wide and long), and past expenses in a third.
There is no column mapping: a file in any other layout is converted once,
with a script or an AI agent, using this page.

Before importing, add the accounts (on the Accounts screen or with
`POST /api/accounts`). Column and account names are matched to account
names, ignoring case.

Each date in the file becomes one check-in. An import can be previewed
first and undone as a whole later.

## Wide layout

One row per date, one column per account. This is how most net worth
spreadsheets are laid out.

```csv
date,TFSA,TFSA [in],TFSA [out],Chequing,Visa
2025-01-31,"10,000.00",,,"2,000.00",450.10
2025-02-28,"10,600.00",500.00,,"1,800.00",
```

- The first column is headed `date`; dates are `YYYY-MM-DD`.
- Each other column is headed with an account's name and holds its
  balance on that date. A blank cell means no balance was recorded that
  day; the account keeps its earlier balance.
- Liabilities (credit cards, loans) are the amount owed, as a positive
  number.
- For investment, registered and property accounts, optional
  `<name> [in]` and `<name> [out]` columns hold money put in and taken out
  since the previous row. They become contributions and withdrawals.
- An account with no `[in]` or `[out]` column has no money in/out data:
  its change over those dates counts towards net worth, but isn't split
  into money put in and market growth. For cash and debt accounts the
  whole change always counts as money put in, so they never need these
  columns.

## Long layout

One record per row: the app's own record format.

```csv
date,account,record,amount,counterpart
2025-03-31,TFSA,balance,10900.00,
2025-03-31,TFSA,contribution,400.00,
2025-03-31,TFSA old bank,balance,0.00,
2025-03-31,TFSA old bank,transfer_out,5000.00,TFSA
2025-03-31,TFSA,transfer_in,5000.00,TFSA old bank
```

- Columns: `date`, `account`, `record`, `amount`, and optionally
  `counterpart` and `moved_on`. Their order doesn't matter.
- `record` is one of `balance`, `contribution`, `employer_contribution`
  (made by an employer, to a group RRSP say), `withdrawal`, `transfer_in`,
  `transfer_out`. Transfers are direct transfers between
  registered accounts; `counterpart` names the other account when it is
  in Snowbank. On a contribution or withdrawal, `counterpart` can name
  the cash account the money came from or went to, as a note.
- `moved_on` is the day the money moved, `YYYY-MM-DD`, when it isn't the
  row's date (a contribution made on 20 December and recorded in the
  January check-in). Contribution room counts it in that day's year. It
  can't be after the row's date.
- Amounts are positive; the record type gives the direction.
- Money moved on a date needs that account's balance on the same date.
- Long files are taken to record all money moved: an account with
  balances and no movement rows had nothing put in or taken out.

## Expenses layout

One expense per row.

```csv
date,amount,group,category,note,type,account
2025-03-01,1400.00,Home,Rent or mortgage,,fixed,Chequing
2025-03-04,82.35,Food,Groceries,Weekly shop,variable,
2025-03-09,-12.00,Food,Groceries,Returned item,,
```

- Columns: `date`, `amount`, `group`, `category`, and optionally `note`,
  `type` and `account`. Their order doesn't matter; any other column is
  refused.
- `amount` is what it cost you. A refund is negative.
- `group` and `category` are matched to your categories, ignoring case.
  Ones Snowbank doesn't have are added by the import.
- `type` is `fixed` or `variable`, for the categories the import adds. It
  is needed on one row of each at least; without it, a category is
  variable. A category you already have keeps its own type.
- `account` names the account it was paid from, which must exist. Its
  balance isn't changed: expenses never change net worth.
- An expense known only by its month (a monthly bill, say) can be dated
  the 1st.
- The preview lists the categories to be added and the rows worth a look:
  a zero amount, an exact repeat of an earlier row, or an exact match of
  an expense already recorded. They are all imported: to leave one out,
  remove it from the file.
- Undoing the import deletes its expenses, and the categories it added
  unless another expense uses them.

## Amounts

`1234.56`, `1,234.56` (quoted, in a CSV), `$1,234.56`, `-12.00` and
`(12.00)` are all read. At most two decimals.

## API

```bash
curl -X POST 'http://127.0.0.1:4310/api/imports?layout=wide&name=history.csv&preview=true' \
  -H 'content-type: text/csv' --data-binary @history.csv
```

- `preview=true` checks the file and returns the counts, the date range
  and any flags, without saving. Drop it to import.
- Errors name the row and column: `Row 3, column “TFSA”: “12,34x” is not
  an amount.`
- `GET /api/imports` lists imports; `DELETE /api/imports/{id}` undoes one.
