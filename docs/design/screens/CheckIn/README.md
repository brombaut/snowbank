The balance check-in: one sheet listing every account with its last value pre-filled, open as a draft through the month. The user types over what changed and adds each contribution or withdrawal under *Money moved*; everything saves as it is typed. *Review* then *Finish check-in* records it.

- The new-date column is highlighted with `ice-tint`; the active cell has the 2px `ice` outline.
- Unchanged rows dim the account name to `ink-3` so changes stand out.
- Money in / out on the sheet are totals of the entries below, read only, for investment, registered and property accounts. Both cells are greyed out (`band`) on cash, card and loan rows, where they never apply.
- A changed row of those accounts has quick add buttons in Money in (*Contribution*, and *Employer* for an RRSP) and Money out (*Withdrawal*). Each adds a *Money moved* entry for that account and goes to its amount.
- *Money moved* is a sheet of entries: date, account, kind (contribution, withdrawal, employer contribution for an RRSP), *Contributed from / Withdrawn to*, amount. *Contributed from / Withdrawn to* lists *Outside Snowbank*, *Direct transfer, other institution* (registered accounts), and every other account. Account dropdowns, here and on the expense and bill forms, show each account's colour beside its name.
- The page head shows status tags: *Filled from* the last check-in, and *Draft* with the time it was last saved.
- *Discard draft* asks for confirmation inline, never in a modal dialog.
- Flags (large jumps, withdraw-and-redeposit) are caution notes below the sheet that name the account, never modal dialogs.
