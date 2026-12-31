<p align="center">
  <img src="docs/design/logos/snowbank-app-icon.svg" width="88" alt="">
</p>

<h1 align="center">Snowbank</h1>

<p align="center">
  Personal finance for Canadians, kept on your own computer.<br>
  Net worth, cash flow, and TFSA, RRSP and FHSA room in one place.
</p>

<p align="center">
  <img src="docs/screenshots/net-worth.png" width="900" alt="The Net worth page: net worth, its change this year, and a chart and table of what changed each month">
</p>

Record your account balances about once a month. Snowbank shows how your
net worth changed and how much of that came from the money you added and
how much from the markets. Add your expenses and pay to see where your
income goes.

There is no sign-up, no bank login and no tracking. Your records are stored
in a folder on your computer.

> **Snowbank is in beta.** It runs from source for now, so you need to be
> comfortable with a terminal. The steps are under
> [Install](#install). What it does today works in every province and
> territory.

## What you can do

### See what changes your net worth

Each month is split into investment contributions, cash, debt paid and
market growth. Joint accounts count at your share, such as 50% of a
mortgage.

### See where your income goes

Cash Flow starts from your income, takes off taxes, deductions and
spending, and shows what was left to invest. It also shows your savings
rate by month.

<img src="docs/screenshots/cash-flow.png" width="900" alt="The Cash flow page: savings rate, income, spending and what was invested, with a breakdown of income">

### Know your contribution room

Enter your starting room once. Snowbank works out what is left in your
TFSA, RRSP and FHSA from the contributions you record, and what you will
have next year.

<img src="docs/screenshots/contribution-room.png" width="900" alt="The Contribution room page: room available today in the TFSA, RRSP and FHSA">

### Follow your investments

See when your investments reached each milestone, how long it took, and
how much was contributions and how much was growth.

<img src="docs/screenshots/investments.png" width="900" alt="The Investments page: investments over time by account, with the milestones reached">

### See when you could reach the next milestone

Projection starts from what you have and what you invest each month. The
default return and inflation come from the FP Canada and Institute of
Financial Planning guidelines, and you can change them.

<img src="docs/screenshots/projection.png" width="900" alt="The Projection page: the months the next three milestones are reached, a chart by year, and the assumptions">

### Bring in what you already have

- **Bank and credit card files:** add a CSV file and sort its transactions
  into categories. Snowbank marks possible repeats.
- **Your own spreadsheets:** import past balances, expenses, pay and
  contribution room from [CSV files](docs/IMPORT.md). You can preview an
  import first and undo it later.
- **Recurring bills:** set up rent or a phone plan once, then confirm it
  each month.

## Your data stays yours

- **It stays on your computer.** Snowbank makes no connections to the
  internet once it is installed, and other computers and websites can't
  reach it.
- **It is backed up.** Snowbank keeps the 20 most recent backups and adds
  one each time it starts and before the first change of each day.
- **You can take it with you.** Export everything as JSON, or your
  balances, expenses and pay as CSV. The database is one SQLite file with
  a [documented format](docs/DATA.md).

The database and its backups are not encrypted, so anyone who can open
your files can read them.

## Install

Snowbank is developed on Linux. You need:

- [Rust](https://rustup.rs) 1.88 or newer, and a C compiler
- [Node.js](https://nodejs.org) 22.12 or newer (24 or newer is best)
- Git

```bash
git clone https://github.com/brombaut/canadian-finance-planner.git
cd canadian-finance-planner
scripts/run.sh
```

The first start takes longer because it builds the app. When the terminal
shows `Snowbank: http://127.0.0.1:4310`, open that address in your browser
and add your first account. Press Ctrl+C in the terminal to stop Snowbank.

Your records are stored in `~/.local/share/snowbank`, outside the folder
you cloned. You can choose another folder during setup.

To update, stop Snowbank and run:

```bash
git pull
npm --prefix ui ci
scripts/run.sh
```

### Try it with made-up data

The demo has eight years of made-up balances and two years of made-up
expenses and pay, which is what the screenshots show. It uses its own folder, separate from your records.

```bash
SNOWBANK_DATA=~/snowbank-demo SNOWBANK_PORT=4311 scripts/run.sh
```

Then, in a second terminal in the same folder:

```bash
scripts/demo.sh http://127.0.0.1:4311
```

Open <http://127.0.0.1:4311>. Delete `~/snowbank-demo` when you are done.

## Roadmap

These are plans, without dates. The [full roadmap](ROADMAP.md) has the
details.

### Next: 1.0, retirement planning

Plans will start from what you actually spend, save and own.

- **Retirement projection:** your cash flow and net worth year by year, and
  the earliest age you could retire on a given level of spending.
- **Taxes:** federal and Québec income tax, now and in retirement,
  including the estimated refund from an RRSP or FHSA contribution.
- **Government benefits:** QPP and Old Age Security, with the age you start
  each one.
- **Scenarios:** compare choices side by side, such as buying a home or
  renting, retiring earlier, or saving more.
- **A savings target:** what your plan needs each month, next to what you
  actually save.
- **French:** the whole app in English and French.

### Then: 1.1, budgeting

- **Monthly targets** by category, suggested from your usual spending.
- **Money set aside** each month for irregular bills, such as car insurance.
- **Rollover** of what you didn't spend, or overspent, into the next month.

### Later

- Tax planning for provinces other than Québec
- Help choosing between a TFSA, RRSP and FHSA
- A range of outcomes when market returns vary
- OFX and QFX bank files, and matching transfers between accounts

### Not planned

A hosted version, online accounts and live bank connections are not planned,
because your data would have to leave your computer.

## Questions, bugs and ideas

[Open an issue](https://github.com/brombaut/canadian-finance-planner/issues).
Please leave out your real balances and account details, including in
screenshots.

To work on the code or write scripts against your data, start with the
[architecture](docs/ARCHITECTURE.md) and the
[API description](docs/openapi.json).

## License

[MIT](LICENSE)
