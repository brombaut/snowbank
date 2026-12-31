# Importing history

Snowbank imports past balances from a CSV file in one of two layouts
(wide and long), past expenses in a third, past pay in a fourth and past
contribution room in a fifth.
For these there is no column mapping: a file in any other layout is
converted once, with a script or an AI agent, using this page. A file
from a bank is different: see [Bank files](#bank-files).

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
date,amount,group,category,note,type,account,one_off
2025-03-01,1400.00,Home,Rent or mortgage,,fixed,Chequing,
2025-03-04,82.35,Food,Groceries,Weekly shop,variable,,
2025-03-09,-12.00,Food,Groceries,Returned item,,,
2025-03-15,900.00,Transport,Car maintenance,Brakes,,,yes
```

- Columns: `date`, `amount`, `group`, `category`, and optionally `note`,
  `type`, `account` and `one_off`. Their order doesn't matter; any other column is
  refused.
- `amount` is what it cost you. A refund is negative.
- `group` and `category` are matched to your categories, ignoring case.
  Ones Snowbank doesn't have are added by the import.
- `type` is `fixed` or `variable`, for the categories the import adds. It
  is needed on one row of each at least; without it, a category is
  variable. A category you already have keeps its own type.
- `account` names the account it was paid from, which must exist. Its
  balance isn't changed: expenses never change net worth.
- `one_off` is `yes` for a cost outside a normal month, which averages and
  comparisons leave out. Blank or `no` otherwise.
- An expense known only by its month (a monthly bill, say) can be dated
  the 1st.
- The preview lists the categories to be added and the rows worth a look:
  a zero amount, an exact repeat of an earlier row, an exact match of
  an expense already recorded, or one a recurring bill has filled in for
  that month and you haven't confirmed. They are all imported: to leave
  one out, remove it from the file, or delete the one filled in.
- Undoing the import deletes its expenses, and the categories it added
  unless another expense uses them.

## Pay layout

One pay per row, or other income.

```csv
date,source,gross,taxable_benefits,pre_tax,taxes,post_tax,take_home,type
2025-01-15,Acme pay,2500.00,40.00,125.00,650.00,15.00,1710.00,pay
2025-04-28,Tax refund,820.00,,,,,,other
```

- Columns: `date`, `source` and `gross`, and optionally
  `taxable_benefits`, `pre_tax`, `taxes`, `post_tax`, `take_home` and
  `type`. Their order doesn't matter; any other column is refused. A blank
  amount is zero.
- `date` is the day it was paid; `source` is the employer, or where it
  came from.
- `gross` is before deductions and without taxable benefits, which are
  taxed but not paid out (employer insurance premiums, say).
- `pre_tax` is deducted before tax (a group RRSP), `taxes` is income tax,
  QPP or CPP, EI and QPIP, and `post_tax` is deducted after tax
  (insurance). All are positive.
- `take_home` is the amount received. Left blank, it is `gross` less the
  deductions and taxes.
- `type` is `pay` for income from work (a salary, a bonus, side work),
  which counts as gross pay and earned income, or `other` for anything
  else (a tax refund, a gift). Blank is `pay`.
- A group RRSP deduction or an employer contribution here doesn't add a
  contribution: those are recorded in check-ins.
- The preview lists the rows worth a look: no gross amount, a take-home
  that doesn't add up, an exact repeat, or a pay already recorded. They
  are all imported.

## Room layout

One year of one plan per row: the room in years before the starting room
entered on the Contribution room screen.

```csv
Account,Year,Total Room,Contributions,Unused Room
TFSA,2023,16500.00,4000.00,12500.00
TFSA,2024,19500.00,7000.00,12500.00
RRSP,2024,21000.00,9000.00,12000.00
```

- Columns: `account` (TFSA, RRSP or FHSA), `year`, `total room`,
  `contributions`, and optionally `unused room`. Their order and case
  don't matter; any other column is refused.
- `total room` is the room for the whole year, before its contributions:
  what was carried over, the new room, and TFSA withdrawals coming back.
- An RRSP contribution in January or February goes with the year it was
  counted against.
- Enter the plan's starting room first. The starting year and later ones are
  left out, as Snowbank works those out; the preview names them.
- These years are history only. Today's room is always worked out from the
  starting room, and check-ins aren't changed.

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

## Bank files

A CSV file from a bank or credit card, on the Bank files view of
Expenses & pay (or `POST /api/bank-files`). It needs a date, an amount and
a label, the bank's description. The rows are sorted in Snowbank before
they become expenses.

- **Columns** are picked when the file is added, starting from a guess, and
  remembered for the next file with the same header. The label can join
  several columns, such as a store's name and its city. The amount can be one
  column, with spending positive or negative, or two, for money out and
  money in. The header can be missing, or have lines above it. Commas,
  semicolons and tabs all work, and so do decimal commas (`45,67`).
- **Dates** can be written in most ways banks do. When every date could be
  read month first or day first, you choose which.
- **Sorting:** each row gets a category or a recurring bill, one at a time or
  several at once, or is skipped (a card payment, a transfer, pay). Choices
  are saved as they are made.
- **Bills:** a row assigned to a bill becomes that bill's expense for the
  month, at the row's date and amount. If the bill already filled one in,
  that one is confirmed. A bill takes one row a month.
- **Repeats:** a row an earlier bank file had too (same date, amount and
  label) starts skipped, so files can overlap; it can be put back. If the
  earlier file is undone, its rows in files still open are to sort again.
- **Possible repeats** are marked, not skipped: a bill's expense of the same
  amount that month, or any expense of the same amount within three days.
- **Saving** turns the sorted rows into expenses, which keep the label. Rows
  not sorted yet stay for later. The file is finished when none are left.
- **Undoing** it deletes the expenses it added, and puts back the bills'
  expenses it changed.
