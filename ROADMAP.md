# ROADMAP

Product name: **Snowbank** (visual language in `docs/design/`).

Scope: a Canadian personal finance and retirement planning tool for one
person, launching for Québec residents and expanding to other provinces
after.

This is a **feature roadmap**: what the user can do and how they do it,
staged as **Alpha → Beta → 1.0 → 1.1**. Architecture and storage format
are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), with the tech
stack.

## Progress

Where things stand. Add a dated line under **Done** when work lands, and
move items between the other lists as plans change.

**Done**

| Date | What |
|---|---|
| 6 Dec 2026 | Feature roadmap |
| 7 Dec 2026 | Architecture, design system, and tech stack (Rust server, Svelte 5 UI) |
| 7 Dec 2026 | Walking skeleton: accounts, check-ins and net worth, served from one local program |
| 7 Dec 2026 | Money in and out at check-in, joint account shares, check-in warnings |
| 8 Dec 2026 | Alpha features: history import, contribution room (TFSA, RRSP, FHSA), savings pace, loan payoff, export, data folder choice, daily backups; screens rebuilt to the design mocks |
| 8 Dec 2026 | Net worth by account chart, saved savings pace assumptions; the Alpha "done when" test passes |
| 8 Dec 2026 | Open check-in: a draft saved through the month, dated money moved with where it came from, finished at month end |
| 9 Dec 2026 | Each month uses the check-in closest to its last day; monthly change shown as labelled bars over a monthly sheet; plain headings throughout |
| 11 Dec 2026 | Saved split into cash, invested and debt paid; a month reads the check-in closest to its end |
| 12 Dec 2026 | Net worth looks back, Savings pace looks forward: Net worth shows the monthly change as stacked bars over a sheet for this year, 1 year, 5 years or all, with investment contributions as their own figure; hovering a month repeats its column of the sheet; money moved counts in the month of the day it moved; average and 3-month average lines; any calendar year can be picked; a new account's first balance counts as saved, with no separate "accounts added" figure; each account's value over the range as a stacked area chart above the accounts sheet; one range picker with a 3 years option; blue and green chart colours; account colours as a grid of 10 colours in 4 shades; Add account opens its row on demand; "Province of residence" |
| 13 Dec 2026 | Monthly change: credit cards count in Debt paid with loans; the cash row is "Chequing & savings" |
| 15 Dec 2026 | Savings pace: "Saved in" the year counts every amount split so far, matching the monthly change sheet |
| 15 Dec 2026 | Contribution room: an Update button on each pool, contributions in plain ink, FHSA room for next year, the TFSA by-year table from two years of history |
| 16 Dec 2026 | Contribution room worked out from one starting number per pool: the RRSP adds 18% of each year's earned income, keeping its March-to-February year; no CRA or NOA sources or badges; each card's edit form opens in the card; a contributions sheet by month for a year or by year over all history, with a Total column; spousal RRSPs moved to 1.0 |
| 16 Dec 2026 | Savings pace renamed Investing pace and counts investment contributions only (chequing, savings and debt paid left out), matching the Net worth figure; the projection starts today and shows investments only, split into put in and growth; the year so far reads Jan 2026 – Nov 2026 like Net worth; the note under the assumptions cut to its source |
| 16 Dec 2026 | Investing pace: when registered room runs out at the monthly amount (unused room plus each year's new TFSA, RRSP and FHSA room); the projection runs 5 years by default, to an age the user can set, as blue and green stacked bars (put in, growth) over a sheet with a column per bar |
| 16 Dec 2026 | Investing pace: past year ends in the chart and sheet (the last 5 for a projection of 5 years or less, else all), put in counted from the first check-in; a Return row (time-weighted, after fees, from recorded months; the assumed return ahead) and the average return since the first check-in under the return assumption; the Return row ahead shows the rate after fees and inflation the bars grow at; "Yours over 5 years" under the return assumption; Return in the year replaces Invested in the year; "Market growth" as on Net worth; a dashed rule between today and the projection; under each put in and growth figure, the change since the column before; amounts in thousands once any reaches a million |
| 17 Dec 2026 | Sidebar in two groups: the views (Net worth, Investing pace, Contribution room) separated by a line from the pages where data goes in (Check-in, Accounts, Import & export); the sidebar stays in place while a page scrolls; Investing pace: the chart columns line up with the sheet, "So far this year" under the year's return; below 1700px wide the assumptions move under the projection, and the chart and sheet scroll sideways once a column would be too narrow for its numbers |
| 17 Dec 2026 | Investing pace: each investment account under the sheet, marked with its colour, with its balance, put in and market growth for the recorded years and each year's change (none for projected years), put in and growth rows tinted in their series colour; negative market growth shows its minus sign |
| 23 Dec 2026 | Investing pace: a Milestones panel (each $100k invested, $25k steps under $100k and larger ones from $2M): when it was reached, how long it took, put in and market growth, with the next three projected in the dollars of the day; the next one among the figures at the top, which wrap in narrower windows |
| 24 Dec 2026 | Beta replanned: expense and pay records with history import, then the cash flow page, expense entry, spending and category targets; bank import and transaction-tracked accounts moved to after Beta |
| 24 Dec 2026 | Expense and category records: categories in groups, fixed or variable, with an editable default set; stored, in the API and in the JSON export; no screen yet |
| 24 Dec 2026 | Expense history import from a CSV file: a preview with the total, new categories and rows to check (zero amounts, repeats, expenses already recorded), undone as a whole; expenses export as CSV |
| 24 Dec 2026 | Expenses page: a month, a year or all dates, by group or category, with the total and its fixed and variable parts; expenses added, edited and deleted in the sheet; categories and groups edited on their own view |
| 24 Dec 2026 | Expenses page: spending by month as fixed and variable bars over a sheet, with the average; a month against the month before and the average of the months shown, a year against the year before, in all and by group and category (the same days while a month or year isn't over); a group or category picked applies to all of it |
| 24 Dec 2026 | Sidebar grouped by topic: what you have (with Check-in), what comes in and goes out, setup |
| 24 Dec 2026 | Pay records: gross, taxable benefits, deductions, taxes and take-home, and other income; a Pay page with totals by year, pay added, edited and deleted in the sheet; history import from a CSV file with a preview, undone as a whole; CSV export |
| 24 Dec 2026 | Pay page: gross pay by month as bars split into take-home, taxes and deductions, over a sheet with the share kept; a year's gross, take-home, taxes and share kept next to the same days of the year before |
| 25 Dec 2026 | Chart colours by topic: orange for expenses, green for pay, teal and blue for what you have; on the Expenses page, green for less spent and red for more |
| 25 Dec 2026 | Expenses chart: 1, 2, 3 or 5 years or all, one bar per month, with the average over the months shown |
| 26 Dec 2026 | Milestones page, looking back only: investments over time with each round amount reached, how long each took, and how much was put in and how much was market growth; milestones and their projected dates removed from Investing pace |
| 26 Dec 2026 | Cash flow page: savings rate, invested, take-home, spent and left over for a month or year, compared with the one before and the average; take-home and spending as lines, savings rate as its own, and a sheet by month with invested by account type |
| 27 Dec 2026 | Faster expense entry: a form at the top of Expenses for one after another, where a note used before brings its category and the categories used most are one click |
| 27 Dec 2026 | Recurring bills: recorded on their date, to confirm as they are or at another amount, without doubling an expense entered or imported for the month; suggested from the fixed costs recorded each month |
| 27 Dec 2026 | Beta trimmed: category targets moved to 1.1; earned income from pay, quarter and custom ranges, and tags moved to later. Left: a searchable expense list, one-off expenses and the final check |
| 27 Dec 2026 | Expense search across all dates by note, category, account, amount or year, with the number found and their total; the expense list sorts by any column |
| 27 Dec 2026 | One-off expenses: marked one by one, or everything in a category or search at once; counted in what was spent, shown as their own part of the chart, and left out of averages and comparisons; kept in the CSV layout |
| 27 Dec 2026 | Beta's "done when" test passes: a made-up year of expenses and pay imported with its odd rows flagged, undone and imported again, with spending, invested and savings rate matching a hand calculation. The walkthrough and two months of real use are left |
| 28 Dec 2026 | First round of walkthrough fixes. Net worth: dates in the card headings, "Total added" in place of "Saved", accounts chart and table side by side. Milestones: investments by account, with what counts, what doesn't, and what each account held at each milestone. Investing pace: cards with recorded figures only, a plain table by year, and no room runway. Contribution room: every year from an imported history, with room carried over, added, used and left. Cash flow: one period picker |
| 30 Dec 2026 | Cash flow, Expenses and Pay reworked after the walkthrough. Cash flow shows where income went (taxes, other deductions, spent, invested, left over) for a period, and by month or year; Left over now takes off what was invested, without counting group RRSP contributions taken from pay twice. Pay is a view of Cash flow. Expenses has an overview, with its list, bills and categories as their own views; clicking a category lists its expenses; the comparisons are in the Spent card. Net worth: one average line on the monthly change chart |
| 31 Dec 2026 | Check-in: quick add of money moved from a changed account's row; Money in and Money out greyed out where they don't apply; "Contributed from / Withdrawn to" in place of "From / to". Account dropdowns, on expenses and bills too, show each account's colour |
| 31 Dec 2026 | Viewing and entering split. Cash flow is for looking: an overview, spending and pay. Expenses & pay is for entering: expenses, pay, bills and categories. Bills list every field in its own column, and expenses still to confirm are coloured |
| 31 Dec 2026 | Bank files, brought forward from after Beta: a CSV from a bank or card, with only a date, an amount and a label, is read with the columns you pick, then sorted row by row or several at once into categories or bills, with rows to skip and possible repeats marked. It can be done over several sittings, and undone |
| 31 Dec 2026 | Cash flow: each bar of the income chart has a line at that month's income, so it shows whether the parts add up to it or pass it. The tables start from income, show what was available to invest, and end at what was added to or taken from cash |
| 31 Dec 2026 | Bank files: saving says how many expenses were saved and how many transactions are left, with a link to the saved ones |
| 31 Dec 2026 | Bank files: transactions an earlier file already had start skipped, so a whole month can be added again; one that only looks like a recorded expense is still marked, not skipped |
| 31 Dec 2026 | Bills list above the suggested ones; Contribution room shows contributions by month above room by year |
| 31 Dec 2026 | Milestones and Investing pace rearranged into looking back and looking ahead. Investments (was Milestones): contributions, average and market growth at the top, the milestones, then every year. Projection (was Investing pace): the months the next three milestones are reached, in today's dollars, over the chart, with the assumptions beside it |
| 31 Dec 2026 | Walkthrough finished. Getting ready to open the repository: other websites in the same browser can't reach the app, MIT license |
| 31 Dec 2026 | README for people finding the repository: what Snowbank does, screenshots, install, the demo and the roadmap. The demo now has expenses and pay |
| 31 Dec 2026 | A move between two investment accounts that takes a few days counts on one day, so one over a year end no longer lowers what was invested in one year and raises the next; contribution room keeps the real days |

**Now**: Alpha in real use. Real net worth data goes in, and feedback is
fixed as it comes.

**Next**
- The rest of Beta: two months of real use.
- The tax engine, built and tested on its own while Beta is underway.

**Later**
- 1.0: planning from actuals (tax, QPP, OAS, projection, scenarios), and
  French; spousal RRSPs.
- 1.1: budgeting.
- Unscheduled: bank import and transaction-tracked accounts.
- After 1.1: see the candidates at the end of this page.

## Thesis

Most retirement planners start from *guessed* inputs (spending, savings
rate, returns). This tool starts from *recorded* actuals — what was earned,
spent, contributed, and what balances did — and projects forward from
there. Daily tracking and long-range planning share one set of data; that
link is the point, not either half alone.

The link runs both ways: recorded actuals set the plan's inputs, and the
plan sets a target back in daily use — the monthly savings it needs, shown
next to what the user actually saves.

Recorded actuals start with balance check-ins, not transactions: savings
is what net worth gained beyond market growth, so the thesis is tested
from the first release.

## Product principles

- **Your data never leaves your machine.** No cloud account, no hosted
  service, no telemetry. The app runs as your own server on your machine
  and works without an internet connection.
- **Open data, no lock-in.** Data is stored in a documented, versioned,
  readable format that scripts and the user's own AI agents can use
  directly, and everything can be exported at any time.
- **Correct before broad.** A wrong tax or contribution-room number is
  worse than a missing feature. Correctness comes from rules built from
  official figures and tested against independent references (hand-filled
  official forms, certified tax software), not from caveats in the
  interface.
- **Sourced defaults.** Where the user's own data can't supply an
  assumption (returns, inflation, indexation), the default comes from a
  published source — never from a guess, or from the user's own few years
  of returns.
- **Useful on day one.** The app gives value from a single balance entry;
  every further setup step is optional and adds capability.

---

## Core concepts

These shape every workflow, so they're fixed up front.

**Accounts come in two tracking levels**, chosen per account and
changeable later:

| Level | What the user records | What it enables |
|---|---|---|
| **Balance-only** | A balance at each check-in, plus money put in / taken out since the last check-in (for investment and registered accounts) | Net worth, savings pace, contribution room, contributions vs. market growth |
| **Transaction-tracked** (after Beta) | Every transaction (entered, scheduled, or imported), plus the bank's balance at each check-in | Everything above, plus reconciliation with the bank |

Every account is balance-only through Beta. Transaction-tracked accounts
come with bank import (see After Beta); on a switch, earlier history
stays as balance snapshots.

**Expenses and pay are records of their own** (Beta). An expense has a
date, an amount and a category, and optionally a note and the account it
was paid from; a pay record has gross pay, taxable benefits, deductions,
taxes and take-home. Neither changes a balance or net worth: balances
come only from check-ins. So spending and cash flow work without
tracking any account's transactions.

**Savings is measured from balances.** Over any period, savings = change
in net worth − market growth − property revaluation: money put into
investments, cash that built up, and debt principal paid down. This works
with balance-only accounts, so savings pace and planning never depend on
recording expenses. The **savings rate** is narrower: invested ÷ gross
pay, where invested is the contributions to investment accounts, the
employer's included, and gross pay includes taxable benefits. Cash left
unspent doesn't count.

**Contributions are recorded once**, in the check-in, including money
deposited straight from a paycheque: the user's group RRSP, DC pension,
or VRSP contributions, and employer contributions (including to a DPSP,
which only the employer can fund). A pay record's deductions describe
the paycheque; they never add a second contribution.

**Contribution room belongs to the person, not the account.** Each
person has one TFSA room, one RRSP deduction limit, and one FHSA
participation room, each shared by every account that draws on it:

| Room pool | Accounts that use it | Rules |
|---|---|---|
| TFSA | Every TFSA | Withdrawals are restored on January 1 of the next year; no over-contribution allowance |
| RRSP | RRSP, group RRSP, and VRSP (the user's and the employer's contributions); a spousal RRSP the user contributes to | Contributions in the first 60 days of a year can be deducted for the prior year; a cumulative $2,000 over-contribution is allowed before penalty tax |
| FHSA | Every FHSA | Room starts the year the first FHSA is opened: $8,000 a year, carry-forward capped at $8,000, $40,000 lifetime; no 60-day rule; no over-contribution allowance |
| None (pension adjustment) | DPSP, DC pension, DB pension | Contributions use no room, but the pension adjustment they create reduces next year's RRSP room |
| None (no contributions) | LIRA, LIF, RRIF | Receive direct transfers only |

Every amount moving into a registered account is one of two things: a
**contribution**, which uses room, or a **direct transfer** from another
of the person's registered accounts (TFSA → TFSA or RRSP → RRSP at
another institution, RRSP → RRIF, LIRA → LIF, FHSA → RRSP), which uses
none. A withdrawal followed by a deposit elsewhere is a withdrawal and a
contribution, not a transfer — the most common way to over-contribute to
a TFSA — so the app flags it. RESPs have their own lifetime limit per
beneficiary; RESP planning is Later.

**Transfers are not spending.** Moving money between the user's own
accounts (a TFSA contribution, a credit-card payment, a loan payment's
principal, a direct transfer between registered accounts) is a transfer:
it never counts as spending or income. Loan interest is spending.

**Balances, not holdings.** The app tracks account balances, not
individual securities. A non-registered account can also record its book
value at check-in (the total cost the brokerage shows), which is enough
to estimate capital gains on withdrawals in the projection. Per-security
holdings, asset allocation, and cost-basis (ACB) tracking are Later.

**One person per data folder.** Room, tax, benefits, and the plan are for
one person. Two things a single person still needs are built in:
- **Ownership share** on each account: 100% by default, 50% for a typical
  joint account. Net worth, savings, and spending count the user's share.
- **Spouse's net income** in the profile (from 1.0), because Québec
  reduces the age, living-alone, and retirement-income amounts on family
  income.

Modelling two people together is Later.

**CAD only at launch.** Foreign-currency accounts are Later.

**English and French.** The interface is built to be translated from
Alpha on, with numbers, dates, and currency formatted per language
(1 234,56 $ in French); French ships with 1.0. The data format is
language-neutral.

**Account types**: chequing, savings, cash, credit card, TFSA, RRSP,
spousal RRSP, group RRSP, VRSP, DPSP, DC pension, FHSA, LIRA, LIF, RRIF,
RESP, non-registered, defined-benefit pension, loan, mortgage, line of
credit, property, other asset, other liability. Each type fixes its room
pool (above), whether it accepts contributions, and how withdrawals are
taxed. Specifics:
- **Spousal RRSP** is recorded from the user's side: either the user's
  own plan funded by their spouse (the user's asset; uses none of the
  user's room), or the spouse's plan the user contributes to (uses the
  user's room; not the user's asset, so its ownership share is 0%).
- **Defined-benefit pension** is an expected income stream, not a
  balance: annual amount, start age, indexation, and any bridge benefit
  to 65.
- **Registered accounts** record their opening date (the FHSA
  participation period runs from the first FHSA opened).
- **Loans and mortgages** amortize by Canadian convention: fixed-rate
  mortgages compound semi-annually; other loans monthly unless their
  terms say otherwise.

**Rules and default assumptions ship with the app.** Limits, brackets,
benefit amounts, and default planning assumptions for each year come with
app updates; nothing is fetched. Default returns, inflation, and growth
rates come from the *Projection Assumption Guidelines* published each
year by FP Canada and the Institute of Financial Planning. If the app
doesn't yet have a year's official figures, it uses an indexed estimate
until an update provides them. This commits the app to a yearly release
calendar: most figures for a new year are published between September
and December, OAS amounts change quarterly, and the Guidelines appear
each spring.

---

## Privacy and storage

| Question | Answer |
|---|---|
| Does the user create an account? | No. There is no sign-up and no remote identity. The user picks (or accepts the default) **data folder** on first launch. |
| Where is data stored? | Only on the user's machine, in that data folder, which they can see and move. Other computers reach it through the app's server, not a synced copy: the data folder must not be in a synced folder (the app warns if it is), but the backups folder can be, for an off-machine copy. |
| What if it's open in two places? | The app refuses to open a folder that's already open. Every screen and agent goes through the one server that owns the folder, so there are no copies to merge. |
| What format is it in? | Open and documented, so the user, their scripts, or an AI agent they run locally can read it directly without going through the app. |
| What if the format changes? | The format is versioned and treated as a public contract: every change is documented, and an app update that changes it takes a backup first, then migrates the folder automatically. |
| Does anything leave the machine? | No, by default. No analytics, crash reporting, or background network calls. Any future network feature (e.g. checking for app updates) is opt-in and never sends financial data. |
| How is data backed up? | Automatically each time the app opens and before any format migration, plus on demand. Backups go to a folder the user chooses, keeping the most recent ones. Restore from any backup. |
| Can the user leave? | Full export to CSV/JSON at any time. |
| Multiple users? | One person per data folder; joint accounts count at the user's ownership share. A sandbox plan is just a second data folder. Modelling two people together is Later. |
| Mistakes? | Each import is a batch that can be undone as a whole; single records can be edited or deleted; backups cover the rest. No per-record change history. |

---

## Release stages

| | Alpha (proof of concept) | Beta | 1.0 | 1.1 |
|---|---|---|---|---|
| Question it answers | Is the app worth opening instead of a spreadsheet? | Can it replace day-to-day spending tracking? | Does planning from actuals deliver? | Does budgeting keep the user ahead of irregular bills? |
| Accounts | Balance-only | Same | Same | Same |
| Data in | Check-in, history import | + Expense and pay records, their history import, recurring bills | + QPP statement, income streams | Same |
| Views | Net worth, contribution room, contributions vs. growth, savings pace | + Cash flow, savings rate, spending | + Full projection, scenarios, plan savings target | + Monthly category targets, sinking funds, rollover |
| Tax / benefits | None (room tracking only; projection is pre-tax) | Same | Federal + Québec tax, QPP, OAS, retirement withdrawals | Same |
| Language | English | English | + French | Same |

Each stage is done when its tests pass (hand-checked synthetic cases)
and its **usage gate** is met: the stage's question answered by real
use, not just by features shipping.

The tax engine is the riskiest piece and needs no interface, so it's
built early — test-first, as a standalone part, while Beta is underway —
and 1.0 is scoped once its difficulty is known. Planning (1.0) ships
before budgeting (1.1) because planning is the thesis.

## Open decisions

- **Projection unit: person or household.** 1.0 plans for one person. If
  modelling two people together (Later) is likely, building the
  projection around a household from the start (of one, in 1.0) avoids
  rewriting it; if not, a person is simpler. Decide before 1.0
  projection work starts.

---

## Alpha — net worth from check-ins (proof of concept)

Proves the core loop: set up in minutes, check in a couple of times a
month, see where you stand and where your actual savings pace leads, and
trust the contribution room figures.

### First-run setup

**Required**
1. Choose a data folder (default offered).
2. Add at least one account: name, type, current balance (all
   balance-only in Alpha), and the user's ownership share if it's joint.

**Optional, offered next** (tracked on a visible setup checklist)
3. Profile: province (Québec at launch), birth year.
4. One contribution room starting number per pool, for the year the
   history starts: TFSA room on 1 January, RRSP room for the year, and
   the year the first FHSA was opened; plus any contributions and
   withdrawals made since that aren't in the history.
5. Loan details: interest rate, payment amount and frequency, and
   compounding (defaults: semi-annual for fixed-rate mortgages, monthly
   otherwise).
6. Import existing net worth / contribution history (see below).

### Data in

- **Balance check-in**: one screen listing every account with its last
  value pre-filled. It stays open through the month as a draft, saved as
  it is typed: the user updates balances whenever they like and adds
  each contribution or withdrawal on an investment or registered account
  as it happens, with its date and where the money came from or went
  to. From a cash account, that is a note (the cash balance already
  shows it); from another registered account, it is a direct transfer
  (no room used); from another investment account, that account gets the
  matching withdrawal. Cash, credit card and loan accounts take a
  balance only. At month end the user finishes the check-in; only
  finished check-ins count in the figures. Monthly figures use the
  check-in closest to each month's last day, so one dated the 3rd
  counts for the month before. Money moved counts in the month of
  the day it moved, whichever check-in holds it. A withdrawal and a
  contribution of the same amount to another investment account within a
  week, in one check-in, are one move, counted on the day it arrived;
  contribution room keeps both days. An account first
  recorded after the first check-in counts its opening balance as saved. For property, a value change
  counts as growth unless entered as money put in (a renovation).
- **History import**: two documented layouts, no column mapping. *Wide*:
  one row per date and one column per account, headed by account name,
  with optional money in/out columns per account — typical for net worth
  history. *Long*: the app's own record format, one row per record. Any
  other layout is converted once with a script or the user's own AI
  agent, guided by the documented format (Beta's column-mapping screen
  for bank files also takes history). Imported periods without money
  in/out show net worth change only; contributions vs. growth and savings
  pace start where that data starts.
- **Validation**: duplicate snapshot dates, sanity warnings on large
  balance jumps, contributions that exceed available room, and a
  withdrawal from one registered account followed by a deposit to another
  of the same kind in the same year (flagged: either it was a direct
  transfer, or it used room).

### Features

**Net worth**
- Total, assets vs. liabilities, and the change and investment
  contributions over any calendar year, the last 1 or 5 years, or
  everything, overall and per account.
- Each month's change split into investment contributions, cash, debt
  paid and market growth, as stacked bars over a sheet (by year for long
  ranges): how much of the change is money put in vs. investment return.
- Debt payoff progress and projected payoff date (from loan details).
- *Nice to have:* per-account goals,
  best/worst months, year-over-year comparison.

**Savings pace** (first test of the thesis)
- Savings per month, measured from balances (see Core concepts),
  employer contributions included.
- Projection: net worth projected forward from current
  balances, average monthly savings over the last 12 months (or as many
  as are recorded), and one return and one inflation assumption, both
  editable, defaulting to the Projection Assumption Guidelines (return
  for a chosen asset mix, less fees). Shown in today's dollars.
- Pre-tax: no tax, benefits, or retirement withdrawals (those arrive in
  1.0).

**Contribution room** (TFSA, RRSP, FHSA)
- Per pool and year: limit, used, remaining, carry-forward; FHSA
  carry-forward cap, lifetime limit, and participation period.
- Room is **projected** forward from the starting point, annual limits,
  and recorded contributions and withdrawals, following each pool's rules
  (see Core concepts); direct transfers use none.
- RRSP room grows each year by 18% of the previous year's earned income,
  up to the annual limit; the user enters earned income once a year. An
  RRSP year runs from day 61 of the year to day 60 of the next, since
  the first 60 days can count for the year before. Pension adjustments
  come with DPSP and DC pension accounts.
- A contributions sheet per pool: by month for a room year, or by year
  over all history.
- Over-contribution warnings, using each pool's allowance: a cumulative
  $2,000 for the RRSP, none for the TFSA and FHSA.

**Data ownership**: backups, restore, full export.

### Stories

- As a new user, I see my net worth within five minutes of first launch,
  without creating any online account.
- As a user, a check-in takes a few minutes: I update what changed and
  note any contributions.
- As a user, I note each contribution the day I make it, with where the
  money came from, and finish the month's check-in when the month ends.
- As a user, I can tell whether my net worth grew because I saved or
  because markets moved.
- As a user, I see my savings pace and where it leads, in today's
  dollars, from balance check-ins alone.
- As a user, before contributing I see how much TFSA/RRSP/FHSA room I
  have left this year across all my accounts, and what I'll have next
  year.
- As a user moving my TFSA to another institution, I record a direct
  transfer and my room doesn't change; if I withdraw and re-deposit
  instead, the app flags it.
- As a user, I enter my earned income once a year and next year's RRSP
  room follows, without looking anything up from CRA.
- As a user with a joint account, my net worth counts my share of it.
- As a user switching from my own spreadsheet, I import years of net
  worth history laid out one column per account.
- As a user, I can point an AI agent or my own script at my data folder
  and it can read everything, guided by a documented schema.
- As a user, I can back up, restore on a new machine, and export
  everything to plain files.

**Done when**:
- A new user with a synthetic set of accounts can set up, import a year
  of wide-format history, do two check-ins, and get net worth,
  contributions vs. growth, savings pace, and room figures that match a
  hand-checked calculation, including: a TFSA withdrawal; a direct
  transfer between two TFSAs (no room used); a withdraw-and-redeposit
  between TFSAs (flagged); an RRSP and a group RRSP sharing one room; an
  RRSP contribution in the first 60 days of the year; next year's RRSP
  room from earned income; and a joint account at 50%.
- **Usage gate**: real net worth data is in the app and real check-ins
  are being done in it. Feedback from that use is fixed as it comes;
  there is no fixed waiting period.

---

## Beta — spending and cash flow

Adds expenses and pay, so the app can replace day-to-day expense
tracking. Built in this order; each step is useful on its own.

### 1. Expenses

- **Expense records**: date, amount, category, optional note, optional
  account. Listed, edited and deleted in the app.
- **Categories** in two levels (group → category, e.g. Food →
  Groceries), each flagged fixed or variable. A default Canadian set,
  editable.
- **History import**: one documented CSV layout. Preview before saving,
  with rows worth a look flagged, not dropped (exact repeats, zero
  amounts, categories not seen before); each import undoable as a batch.
  Any other layout is converted once with a script or the user's own AI
  agent, kept outside this repo.

### 2. Pay

- **Pay records**: date, source, gross, taxable benefits, pre-tax
  deductions, taxes, post-tax deductions, take-home. Entered or imported
  the same way as expenses. Irregular income (bonus, side income, tax
  refund) is a record too.

### 3. Cash flow

- For a month, a year or all dates: the savings rate and where income
  went (taxes, other deductions, spent, invested, added to cash), compared
  with earlier months.
- Charts: savings rate, and income by month or year over a sheet.
- Spending and pay each have a view of the same page, to look at only;
  both are entered on Expenses & pay.
- Invested comes from the contributions already recorded in check-ins.

### 4. Expense entry

- A fast form for one expense after another, remembering recent
  categories and notes.
- **Recurring bills** (rent, insurance, subscriptions) fill themselves in
  on their date, to be confirmed or edited.
- **Bank files**: a CSV with a date, an amount and the bank's label is
  sorted into categories and bills in the app, over as many sittings as
  it takes. Columns are picked once per bank.

### 5. Spending

- By group and category, fixed vs. variable, over a month, a year or
  several years, with category drill-down and trends.
- A searchable, sortable expense list.
- **One-off** expenses (a car repair, a wedding) can be flagged and left
  out of typical spending.

### Stories

- As a user, I import years of expenses and pay from my spreadsheet, see
  what looks odd before saving, and can undo it in one step.
- As a user, I see each month what share of my gross pay I invested, and
  how that compares with the months before.
- As a user, I log an expense in a few seconds.
- As a user, my rent and other regular bills are filled in for me.
- As a user, I find any expense by its note, category or amount.
- As a user, a car repair doesn't change what a normal month looks like.

**Done when**:
- A synthetic user's year of expenses and pay imports with the odd rows
  flagged and can be undone; and monthly spending, with and without
  one-offs, invested and savings rate match a hand-checked calculation.
  Expenses and pay never change net worth.
- **Walkthrough**: the user has gone through every page, and their comments
  are dealt with.
- **Usage gate**: imported history matches the monthly totals of the
  tracker it came from, and the app has replaced that tracker for two
  months of real use.

---

## 1.0 — planning from actuals

Delivers the thesis: plans built on recorded data. Ships in English and
French.

### Setup additions

- Profile: spouse's net income, if any (for Québec's family-income
  credits).
- QPP: figures from the user's Retraite Québec statement of
  participation.
- Income streams: a defined-benefit pension, and any other expected
  income (see Building blocks below).
- Book value for non-registered accounts, recorded at check-in.

### Planning

Defaults come from recorded data where the user has it (spending,
savings, balances) and from published sources where they don't (returns,
inflation, indexation); the user can override any assumption.

1. **Spending baseline**: typical annual spending, from the best data
   available — 12 months or more of recorded expenses, one-off expenses
   excluded; otherwise 12 months or more of check-ins with take-home
   income (from pay records, or entered as an annual figure), as
   income − savings, which works with check-ins alone and catches
   seasonal costs; otherwise the months available,
   annualized. With under 3 months of either, the user enters an
   estimate. The user can adjust any baseline.
2. **Tax estimate**, federal + Québec, current and future years with
   stated indexation assumptions. Scope: employment income, investment
   income (interest, dividends, capital gains), retirement income
   (QPP/CPP, OAS, RRSP/RRIF and pension withdrawals), RRSP and FHSA
   deductions, QPP, QPIP and EI contributions. Not supported:
   self-employment and business income. Québec is the most distinct
   province, so it forces the engine to treat provinces properly from day
   one: a separate provincial return (TP-1, Revenu Québec), the federal
   Québec abatement, QPP instead of CPP, QPIP instead of part of EI, and
   Québec's own credits — including the age, living-alone, and
   retirement-income amounts, reduced on family income. The engine mainly
   feeds the projection; its one standalone use is an estimated refund
   for a planned RRSP or FHSA contribution.
3. **Investment income without holdings**: for non-registered accounts,
   the projection splits returns into interest, eligible dividends, and
   capital gains by an editable mix, and taxes the capital gain on each
   withdrawal in proportion to the account's unrealized gain (balance −
   book value).
4. **Projection**: year-by-year cash flow and net worth to a chosen end
   age, seeded from the spending baseline, actual savings, and balances.
   Return, inflation, and income-growth defaults come from the Projection
   Assumption Guidelines (returns from its asset-class figures for the
   user's asset mix, less fees), never from the user's own past returns;
   all are editable. Shown in today's dollars by default, with a toggle
   to future dollars. Results are shown across a range of life
   expectancies (e.g. 85 / 90 / 95, editable), so the age savings run
   out is visible rather than hidden behind one end age.
5. **Retirement withdrawals (simple)**: a fixed, documented order of
   drawing from accounts in retirement, plus the mandatory rules — RRSP
   converted to a RRIF by the end of the year the user turns 71, and RRIF
   minimum withdrawals. Optimizing the order is Later.
6. **Government benefits**: QPP (start age 60–72; CPP 60–70 outside
   Québec) and OAS (65–70, with clawback) estimates. QPP comes from the
   user's statement of participation, since the app never has the full
   earnings history, adjusted for the chosen start age with the official
   factors (the early-start reduction itself depends on the pension
   amount); until a statement is entered, it's estimated from current
   employment income. OAS uses years of Canadian residence after 18 (40
   for the full pension) and includes the 10% increase at 75. The OAS
   clawback uses net income as defined on the return — RRIF and RRSP
   withdrawals, QPP/CPP, OAS itself, pensions, grossed-up dividends, and
   taxable capital gains; TFSA withdrawals excluded — against that year's
   indexed threshold.
7. **Building blocks**: every plan and scenario is assembled from three
   kinds of dated items — a one-time amount (an inheritance, a car,
   closing costs); a recurring amount over a period, indexed (a DB
   pension with its bridge benefit, part-time work in retirement, rent, a
   raise); and an asset or debt added at a date (a home, a mortgage).
   Templates pre-fill common combinations.
8. **Home purchase** (template): purchase year and price; down payment
   from savings, an FHSA withdrawal, and/or a Home Buyers' Plan
   withdrawal from the RRSP (repaid over 15 years, with any missed
   repayment added to income); closing costs (Québec's welcome tax,
   notary) and mortgage default insurance when the down payment is under
   20%; mortgage rate, term, and amortization; property value growth and
   rent increases (defaults from the Projection Assumption Guidelines);
   ownership costs replacing rent. Enough to compare buying vs. renting;
   principal-residence tax rules and rental property are Later.
9. **Retirement questions**: earliest retirement age for a given spending
   level; spending supportable for a given retirement age.
10. **Scenarios**: named what-ifs (retirement age, savings, spending, a
    home purchase, a job change, extra debt payments: interest and time
    saved), built from the same building blocks and templates and
    compared side by side.
11. **Plan savings target**: the chosen plan sets the monthly savings it
    needs, and the dashboard shows it next to the actual savings pace, so
    daily tracking shows whether the plan is on track.

### Stories

- As a user, my projection uses what I actually spend and save, not a
  number I guessed — and one-off costs don't distort it — even if I've
  only ever done balance check-ins.
- As a user, I can ask "if I save $500 more per month, when can I
  retire?" and get an answer with the assumptions shown.
- As a user, I can compare "buy a home in 3 years" vs. "keep renting" on
  net worth at 65, including closing costs and an FHSA or Home Buyers'
  Plan withdrawal.
- As a user with a defined-benefit pension, my projection counts it as
  income from the age it starts.
- As a user, I see every assumption (inflation, returns, tax indexation)
  in one place and can change it.
- As a user, I see the estimated tax refund from a planned RRSP or FHSA
  contribution before I make it.
- As a user, my retirement projection respects the RRIF conversion at 71
  and minimum withdrawals, so its tax figures are realistic.
- As a user, my everyday dashboard shows the monthly savings my plan
  needs next to what I actually save.
- As a French-speaking user, I use the whole app in French.

**Done when**:
- For a set of synthetic Québec taxpayers — employment, retirement, and
  investment income, including one whose spouse's income reduces the
  Québec age amount — federal and Québec tax match hand-filled official
  forms (federal return, TP-1 and schedules) and certified tax software,
  to the dollar.
- A projection for a synthetic user — including a home purchase with an
  FHSA withdrawal and closing costs, a DB pension with a bridge benefit,
  non-registered withdrawals with capital gains, and RRIF conversion at
  71 — matches a hand-checked calculation.
- An OAS clawback example (income above the threshold, mixing RRIF
  withdrawals, QPP, and dividends) matches a hand calculation from the
  official threshold and rules, and certified tax software.
- Every screen is available in French.
- **Usage gate**: a plan seeded from at least a year of real recorded
  data has replaced a guessed-input plan (spreadsheet or calculator).

---

## 1.1 — budgeting

Not zero-based: the user isn't required to assign every dollar (that mode
is Later).

- **Monthly targets** per category, optional and suggested from typical
  spending (average of recent months, one-offs excluded); spending vs.
  target, with drift warnings mid-month.
- **Target types**: a fixed monthly amount (groceries); an amount needed
  by a date (car insurance due in October, so set aside 1/n each month);
  a balance to build and keep (emergency fund).
- **Sinking funds** are categories with a by-date or balance target: they
  carry a running balance that builds monthly and is spent down when the
  bill arrives.
- **Rollover**: unspent or overspent amounts carry into next month's
  category balance.
- **Quick fill**: set this month's targets in one action from "what my
  targets need", "same as last month", or "my average spending".
- **Planning baseline**: with under 12 months of history, the spending
  baseline adds sinking-fund targets to cover seasonal costs not yet
  seen.

### Stories

- As a user, I set up next month's budget in one click from my targets.
- As a user, when my annual car insurance bill arrives the money is
  already set aside in its sinking fund.

**Done when**:
- Budgeting for a synthetic user — a by-date sinking fund and a month of
  rollover (one category under, one over) — matches a hand-checked
  calculation.
- **Usage gate**: the app has been used for real budgeting for two
  months, with at least one irregular bill paid from a sinking fund.

---

## After Beta — bank import and tracked accounts

Not scheduled. Worth building once entering expenses by hand is the
bottleneck.

- **Transaction-tracked accounts**, with the bank's balance entered at
  check-in and the gap from the app's own balance shown and resolved.
- **Bank/card file import**: OFX/QFX (CSV files come with Beta).
- **Transfer matching**: the two sides of a transfer are one record, and
  a transfer into an investment account fills in its contribution.
- **Payee cleanup and memory**: readable payee names, each remembering
  its last category.
- **Review queue**: imported transactions approved one by one or in bulk.
- **Split transactions**: one purchase across several categories.
- **Pension adjustment** estimated from pay records for DPSP and DC
  plans, entered from the T4 for a DB plan.

---

## After 1.1 — next candidates

- **Contribution strategy**: TFSA vs. RRSP vs. FHSA trade-offs given
  income and room; FHSA → RRSP transfer if no home is bought.
- **QPP / OAS timing comparison**: compare pairs of start ages by running
  each through the full projection — not a standalone break-even age —
  since timing changes withdrawals, taxes, and the OAS clawback. Shows
  after-tax spending and the age savings run out for each pair across the
  life-expectancy range; presents the trade-offs without naming a single
  "best" age. Every result matches an ordinary projection run with the
  same inputs.
- **Uncertainty**: range of outcomes from varying returns (Monte Carlo
  and/or historical backtest), once the deterministic projection is
  trusted.
- **More provinces** after Québec.
- Alpha nice-to-haves not yet shipped (goals, best/worst
  months, year-over-year).
- Smarter auto-categorization beyond payee memory (amount and memo
  rules).
- Earned income for RRSP room filled in from pay records.
- Spending over a quarter or custom range; tags across categories (a
  trip: its flights, food and hotels).
- Saved custom views: a chosen subset of categories or accounts across
  groups (e.g. "car costs", "kids").
- Cleared flags in reconciliation: transactions marked as they match the
  bank, so a gap is found faster.

## Later — only if a real need appears

- **Quick expense entry from a phone.** Reaches your own server over the
  local network or Tailscale (see `docs/ARCHITECTURE.md`); phone screens
  come after 1.0.
- **Modelling two people together**: household totals, both people's tax,
  room, and benefits, and the features that need them: pension income
  splitting, spousal RRSP strategy, survivor benefits. Ownership shares
  and the spouse's net income are in from the start (see Open decisions
  for the projection's unit).
- **Zero-based (envelope) budgeting mode**, opt-in: every dollar on hand
  is assigned to a category ("ready to assign"), overspending is covered
  by moving money between categories, credit-card payment categories (card
  spending moves money into a payment category), "get a month ahead"
  tracking, and age of money (how long money sits before it's spent).
  Gated on data entry being fast enough (likely phone entry), since the
  method only works if every transaction is recorded.
- **Foreign-currency accounts** (USD first).
- **Holdings**: securities, asset allocation, and per-security ACB and
  capital-gains tracking for non-registered accounts (account-level book
  value is part of 1.0).
- PDF statement parsing.
- Receipt photos attached to transactions (most useful once phone entry
  exists).
- Retirement-phase tools: RRSP meltdown, withdrawal-order optimization,
  LIF withdrawal limits, detailed defined-benefit options (commuted
  value, survivor options).
- RESP planning; rental property and principal-residence tax rules;
  estate and probate estimates; PDF report export.

## Explicitly out of scope

Revisit only deliberately:

- Cloud sync, a hosted version, online user accounts, live
  bank/brokerage connections — they break the privacy model. (A local
  passphrase for local-network access is not an account.)
- A built-in AI chat assistant or third-party automation integrations —
  instead the data and the app's local API are open, so users bring their
  own agent or script.
- Shared budgets across separate users — modelling two people together
  (Later) covers one household in one data folder.
- Cross-border / expat tax, self-employment and business income,
  corporate/holdco structures, insurance needs analysis, composite
  "readiness" scores — large surface or easy-to-get-wrong rules for a
  single-user tool.
