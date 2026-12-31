# Architecture

How Snowbank is built, decided against the workflows in
[`ROADMAP.md`](../ROADMAP.md). The tech stack, chosen against these decisions, is at the
end. Scope here is **Alpha** unless a section says otherwise;
later stages are noted so Alpha doesn't block them, not so Alpha builds
them.

## Shape

Snowbank is a **self-hosted, single-user server** that serves a web UI.
The server owns the data folder; every screen is a client of its API.

```
Linux machine
  └─ Snowbank server ── owns the data folder (SQLite, lock, backups, migrations)
        │  serves the web UI + a JSON API
        ├─ localhost      → browser on the same machine, or a local agent   (Alpha)
        ├─ local network  → other computers, with a local passphrase        (later)
        └─ Tailscale      → anywhere, no ports open to the internet         (later)
```

- **Alpha listens on `127.0.0.1` only** and has no authentication.
- **Audience for now:** people comfortable running a service. Desktop
  packaging (the same server inside an app window) is later.
- **Phone screens** come after 1.0, as a few dedicated screens (quick
  entry, check-in, net worth), not the desktop sheets shrunk.
- **No offline editing.** The UI needs the server.

## Layers

```
┌─ UI (browser) ───────────────┐   renders sheets, collects input,
│  no money calculations       │   formats numbers and dates
└──────────────┬───────────────┘
               │ JSON API
┌─ Server ─────▼───────────────┐   validation, requests, previews
│  ┌─ Engine ───────────────┐  │   pure calculations: net worth, room,
│  │ no I/O, no database    │  │   pace (later: tax, projection).
│  └────────────────────────┘  │   Facts in, results out.
│  ┌─ Storage ──────────────┐  │   SQLite, lock, backups, migrations,
│  └────────────────────────┘  │   import batches
└──────────────────────────────┘
```

- **All money calculations run in the engine**, on the server. The UI
  only displays results, so the API and the screen always agree.
- **The engine is pure**: it takes facts and returns results, with no
  database or network access.
- **Money is integer cents.** Rates use an exact type. Rounding happens
  only where CRA or Revenu Québec rules say it does.
- **Every value carries provenance**: recorded, projected, or
  estimated, plus its source and as-of date. The engine sets it; the UI's
  ink-vs-pencil styling (see [`design/`](design/README.md)) reads it.

## API first, for humans and agents

The API is the product; the web UI is one client of it. **The UI has no
private endpoints**: anything a person can do on screen, an agent can do
through the API.

Alpha:
- An agent on the same machine (e.g. over SSH) calls the API on
  localhost.
- Writes that change many figures (check-ins, finishing the open
  check-in, history import) accept `preview=true`: the server returns what would change, including
  flags, without saving. The caller then commits. Imports are undoable
  batches.
- Error messages say what is wrong in the user's terms ("TFSA
  contribution exceeds available room by 1,200.00 as of 2026-12-01").
- Responses include provenance with every amount.
- A machine-readable API description (OpenAPI), generated from the
  server code: served at `/api/openapi.json` and committed as
  [`openapi.json`](openapi.json). A test fails if the committed file is
  out of date.
- `GET /api/status` lists warnings, such as a data folder inside a
  synced folder.

Later: an MCP server and a CLI, both thin wrappers over the API (after
Alpha, possibly after Beta).

Agents may also read the SQLite file directly (it's a documented
contract), but **every write goes through the server**, so the lock,
checks, backups and undo apply.

## Data

### Storage

- **One SQLite file** in the data folder. Its schema is documented and
  treated as a public contract (see ROADMAP, Privacy and storage).
- Users read it with scripts or agents; a full CSV/JSON export is
  available on demand.
- **The live data folder must not be in a synced folder** (Dropbox,
  Drive, Syncthing): a sync tool copying a database mid-write can corrupt
  it. The app warns if the folder looks synced (a sync tool's folder
  name or marker file in the path), on start and on screen. Other computers reach
  the data through the server, not through a synced copy.
- **The backups folder may be synced**, for an off-machine copy:
  backups are finished files that never change.

### Facts only

The database stores only what the user recorded. Everything else is
calculated by the engine on each request; Alpha has no cached totals.

| Stored (recorded facts) | Calculated per request |
|---|---|
| Profile (birth year, province, first-FHSA year, …) | Net worth, assets vs. liabilities |
| Accounts (type, ownership share), loan details | Change since last check-in, contributions vs. growth, payoff date |
| Check-ins: a date and balances for the accounts touched | Contribution room per pool |
| Money movements in a check-in: contribution, withdrawal, or direct transfer (with the other account), each with the day it moved | Savings pace, 12-month average |
| The open check-in: a draft of the month's check-in | |
| Room starting points | Flags (large jump, withdraw-and-redeposit, over-contribution) |
| Import batches (each record notes its batch) | Projected values |

**The check-in is open through the month.** Balances and money moved are
entered into a draft as they happen and saved as typed; finishing it
makes the check-in. Only finished check-ins count in any figure. Each
amount moved has its own date, and contribution room counts it in that
date's year. Money moved names where it came from or went to: a cash
account is a note only (its balance already shows the money leaving);
another registered account that allows it makes a direct transfer; any
other investment account gets the matching withdrawal or contribution.

**Check-ins are partial.** A check-in records only the accounts the user
updated. An account's balance on any date is its latest recorded balance
on or before that date; net worth sums those.

If a later stage's data volume makes a calculation slow, add caching
then.

### Yearly figures

Limits and amounts for each year ship **inside the app** as data files in
`crates/engine/data/`, never in the user's folder, and each file names its
source:

- `limits.json`: CRA's TFSA and RRSP dollar limits by year, and the FHSA
  amounts. A year CRA hasn't published is estimated from the latest one.
- `assumptions-<year>.json`: the Projection Assumption Guidelines for
  that year (inflation, returns by asset class).
- Later: tax brackets and benefits.

Each figure is official or estimated; estimated figures are shown in
pencil. A new year's figures arrive with an app update.

The schema, backups, restore and export are described for users and
agents in [`DATA.md`](DATA.md).

## Running it

- **One process.** Run it by hand or as a systemd user service.
- The data folder is `SNOWBANK_DATA` if set, else the folder chosen in
  the app (remembered in `~/.config/snowbank/config.json`), else
  `~/.local/share/snowbank`.
- **Lock:** a lock file in the data folder stops a second server opening
  it.
- **Format versions:** the SQLite file stores its schema version. On
  start, an older file is backed up, then numbered migrations run in
  order. A file newer than the app refuses to open, with a clear message.
- **Backups:** a copy on every start (which covers migrations) and before
  the first change of each day, into the backups folder, keeping the most
  recent 20. Restore in Alpha: stop the
  server and copy a backup into place.

## Translation

All visible text goes through one translation function from Alpha on.
The API returns raw values; the UI formats numbers, dates, and currency
with the platform's locale formatting (`en-CA` in Alpha, `fr-CA` from
1.0). No hard-coded user-facing strings.

## Testing

Tests are **end-to-end scenarios**: a synthetic data set is written
through the API, and the figures read back are checked against values
worked out by hand. Each scenario covers a real workflow (a year of
check-ins, a TFSA withdraw-and-redeposit, a partial check-in, an open check-in finished at month end, a format
migration on a temporary data folder).

No per-function unit tests by default. Add a narrower test only where a
scenario can't pin down a failure, and keep the suite fast. UI is checked
by hand in Alpha.

## Tech stack

Chosen for agents and the compiler: the code is written and maintained by
agents, so strong types and compiler-caught domain mistakes outweigh
compile speed or human familiarity.

### Backend: Rust

A single static binary with SQLite and the built UI inside it. Rust's
enums with exhaustive matching turn a forgotten case (an account type, a
room pool, a provenance kind) into a compile error rather than a wrong
figure.

| Need | Choice |
|---|---|
| HTTP | `axum` + `tokio` |
| SQLite | `rusqlite`, `bundled` feature (SQLite compiled in) |
| Migrations | Numbered `.sql` files tracked with SQLite's `user_version`; no migration library |
| Money | Our own `i64` cents type, not interchangeable with plain integers |
| Rates | `rust_decimal` |
| Dates | `chrono` (`NaiveDate`; no time zones) |
| JSON | `serde` |
| API description | `utoipa`: the OpenAPI description for agents, and the source of the UI's TypeScript types |
| UI in the binary | `rust-embed` |
| Tests | `cargo test`, calling the router in-process against a temporary data folder |

**Crates:** `engine`, `storage`, `server`. `engine` depends on neither
SQLite nor HTTP, so the compiler keeps it pure.

### Frontend: Svelte 5

A single-page app built with Vite, without SvelteKit (the Rust server
already does routing and serving). TypeScript types for API calls are
generated from the OpenAPI description, so the UI can't drift from the
API. Node is needed only to build; the shipped binary is self-contained.

Models have seen far more Svelte 4 than Svelte 5, so:
- `svelte-check` runs in the build, and outdated syntax fails it.
- Agents use Svelte's documentation for language models
  (`svelte.dev/docs/ai`).

Styling is `docs/design/bundle.css`, with its CSS variables generated
from `docs/design/tokens.json`. Screens follow the mocks in
`docs/design/screens/`. Charts use Observable Plot, styled with the same
tokens (`ui/src/lib/chartStyle.ts`): minimal marks, hairline grid, mono
axis labels.

## Other websites

There is no login, so the server refuses requests that a website open in
the same browser could make: the address asked for must be this computer
(`127.0.0.1`, `localhost` or `[::1]`), and a request sent by a page must
come from Snowbank's own page. Scripts and agents on the computer are not
affected. Network access (below) will need its own addresses allowed.

## Not in Alpha

Authentication, local-network and Tailscale access, MCP, CLI, desktop
packaging, phone screens, a restore button, caching, and handling of
conflicting synced copies (replaced by the synced-folder warning).
