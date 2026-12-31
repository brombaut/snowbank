# Snowbank

*Working papers for your net worth: recorded in ink, projected in pencil.*

This is the visual language for the **Alpha** of Snowbank, a Canadian personal-finance planner (see `../../ROADMAP.md`): net worth from balance check-ins, savings pace, and TFSA / RRSP / FHSA contribution room. The app should feel like a well-kept set of an accountant's working papers: ruled, exact, quiet, and easy to audit. It is not a dashboard and not a fintech app. Nothing glows, nothing celebrates.

All figures in the mocks are synthetic.

## Principles

1. **The sheet is the interface.** Data lives in ruled tables (hairlines, a labelled header row, subtotals and double-ruled totals) so it reads like a well-kept ledger. No column letters or row numbers: nothing in the app refers to a cell, so they would only be decoration. Charts back the sheet up; they never replace it.
2. **Ink vs. pencil.** A figure the user recorded or confirmed is set in `ink`. A figure the app projected or estimated is set in `pencil`, in italics. Projected columns sit on `pencil-tint`. This is the most important rule in the system: the user must always see which numbers are facts and which are forecasts.
3. **Show your working.** Every total can be traced: statements read top to bottom (room on 1 Jan − contributions = available), with a single rule above a subtotal and a double rule under a total, as on paper. Sources and as-of dates are always shown.
4. **One brand colour, used sparingly.** `ice`, a deep teal, is the brand colour in the interface. Its lighter steps `ice-mid` and `ice-pale` appear only in the logo and as chart series. Charts take a colour by topic, so a page is recognizable at a glance: teal and the blues for what you have, burnt orange (`chart-spent`) for spending, green (`chart-pay`) for pay. Buttons, links and selection stay `ice` on every page. Red ink (`debit`) is for liabilities, negatives and spending more than before, never decoration. Each account also has a colour the user picks from a grid of `account-*` tokens: ten colour families (red, orange, yellow, green, teal, blue, indigo, purple, pink, brown), one per row, each in four shades from 1 (light) to 4 (dark) across. New accounts take the third shades first, in an order that keeps neighbours apart in hue. The colour appears as a swatch beside the account name and as the account's series in charts, never as text colour.
5. **Calm by default.** Flags are margin notes, not pop-ups. No confetti, no streaks, no gradients, no dark theme.

## Content fundamentals

- **Voice:** a competent bookkeeper speaking to a client. Plain, specific, never chirpy. Say what happened and what it means: "TFSA · old bank went from 8,120.00 to 0.00. You marked it as a direct transfer, so no room is used."
- **Use CRA's words** for registered-account terms: *contribution room*, *deduction limit*, *unused contributions*, *direct transfer*, *Notice of Assessment (NOA)*. Spell an acronym out the first time on a screen.
- **Always give a date.** "As of 1 Dec 2026", "Room on 1 Jan 2027". A figure without a date is not trustworthy.
- **Cite defaults.** An assumption shows its source as a numbered footnote (`.cfp-ref`): "Projection Assumption Guidelines (FP Canada · IQPF), 2026".
- **Sentence case** for titles and buttons; sidebar labels start every word with a capital (Net Worth, Check-In). Column headers and field labels are UPPERCASE `label` style.
- No exclamation marks, no emoji, no "Great job!".

## Numbers

| Rule | Example |
| --- | --- |
| Amounts in tables: mono (`figure`), tabular, right-aligned, two decimals, no `$` | `96,410.88` |
| Headline figure: whole dollars with `$` (`figure-xl`) | `$414,461` |
| Negatives and liabilities: parentheses **and** `debit` | `(262,410.33)` |
| Positive change: leading `+` and `ice` | `+7,601.85` |
| Compared with before or the average: `less-spent` green for better, `debit` for worse (more spent, less invested), always with the word | `351 less` |
| Projected: `pencil` + italic; unpublished estimate adds a dotted underline | *`14,380.00`* |
| Nothing recorded: an em dash in `ink-3` | `—` |
| Dates in inputs: ISO; in text: `1 Dec 2026` | `2026-12-01` |

French (1.0) formats as `1 234,56 $`; keep columns wide enough for it.

## Visual foundations

- **Colour:** paper (`paper`) behind, sheets (`sheet`) on top, hairlines (`rule`) between cells, `band` for totals rows; `ice-deep` for the sidebar, with light text. Text in `ink` / `ink-2` / `ink-3`. One theme only: *Working paper*.
- **Type:** three families, each with a job. **Source Serif 4** for screen and section titles (a document, not an app). **Public Sans** for interface text (sober, public-service plain). **IBM Plex Mono** for every amount (columns line up to the cent). All three are bundled with the app (no font requests at run time); the weights used are listed in `ui/src/fonts.ts`.
- **Grid:** rows are 36px (`space-2` padding). Cells pad `space-3` horizontally. Panels pad `space-4`, sit `space-6` apart; page margin `space-8`.
- **Shape:** square cells (`radius-0`), 2px on controls (`radius-1`), 4px on panels (`radius-2`) and nothing rounder.
- **Depth:** one shadow, `shadow-sheet`: a sheet resting on the desk. Otherwise borders.
- **States in the sheet:** selected row `ice-tint`; the cell being edited gets a 2px `ice` outline; a flagged row `caution-tint`; an error row `debit-tint`; a projected column `pencil-tint`.
- **Charts:** flat fills from the palette, 1px `rule` gridlines, mono 11px axis labels, a legend in words. Recorded series are solid `ink` or `ice` (then `ice-mid`, `ice-pale` for further series), or the topic's colour and its lighter steps on Expenses and Pay; projected series are dashed `pencil` with a word label, no tinted field. Figures belong in the sheet or in labels on the chart. The one exception: hovering a column of a chart drawn over a sheet shows a box repeating that column of the sheet, with each series' swatch, so nothing in it is new; where the columns are too many for a sheet (several years by month), the box holds the figures. Otherwise tooltips only explain what a button or control does.

## Logo

The mark is three layers of drifted snow rising left to right, on an ink ground line. It reads two ways at once: a snowbank building up over a winter, and a stacked area chart of balances growing. The layers run `ice-pale` (top), `ice-mid`, `ice` (base), separated by thin gaps in the background colour.

- **Lockup:** the mark at 24px beside "Snowbank" in Source Serif 4, 600, 19px, `ink`. The sidebar uses `.cfp-mark` with the inline `.cfp-logo` SVG.
- **App icon:** the layers in pale tints on an `ice-deep` tile, with no ground line. Files: `logos/snowbank-mark.svg`, `logos/snowbank-app-icon.svg`.
- **Smallest size:** 16px. Below that, use the name alone.
- **Keep the curves.** Soft drift edges, not straight chart segments; the steeper climb is part of the mark.
- **No maple leaf in red, and no navy with red.** Canada's parties own those combinations (a red leaf in a blue C is the Conservative mark; red and orange leaves belong to the Liberals and the NDP). Snowbank should never look partisan. If a Canadian touch is wanted, a white leaf set into the base layer is the only approved form.
- Never recolour the layers out of order, add a gradient, or put the mark on a busy photo.

## Iconography

Almost none. The system uses accounting marks instead of an icon set:

- **Tick** (✓ drawn as a 1.6px `ice` stroke): the auditor's tick, meaning confirmed against a source (CRA, NOA, a statement).
- **Triangle** in `caution`: needs a look before saving.
- **Circle-bang** in `debit`: over a limit or invalid.
- **Arrows** (→ ←) in text for direct transfers.

Draw marks inline as SVG at 12–16px; never pair an icon with every nav item.

## Layout

App shell: a 208px `ice-deep` sidebar headed by the logo lockup (lighter layers, white ground line), then plain text sections in light text (no numbers or icons; the active one on a lighter fill, no side bar): grouped by topic with a hairline between groups and no group names: what you have (Net worth, Investments, Projection, Contribution room, Check-in), what comes in and goes out (Cash flow, with Pay as a view of it, and Expenses), setup (Accounts, Import & export). Then a main column. Each screen opens with a page head: an uppercase `label` only when it adds something (a step, a source), a serif `display` title, then status labels for its facts (`.cfp-meta`: uppercase label, mono value, e.g. AS OF 30 Nov 2026), and at most one primary button on the right. A screen with several views lists them as text links under the page head, the current one underlined in `ice`; the first is the overview. No explanatory sentences under a title or in a panel head: if a heading needs a sentence to make sense, fix the heading. Headings are plain nouns ("Monthly change", "Projection"), never phrases or questions ("Where each month's change came from", "At your current pace"). Nothing that duplicates the sidebar (no "New check-in" button on a screen the sidebar already reaches). No keyboard shortcuts and no shortcut hints; Enter and Tab only do what they do in any form or spreadsheet. Under it, a summary strip (cells sharing hairlines), then panels.

## Screens in this system (Alpha)

| Card | Covers (roadmap) |
| --- | --- |
| FirstRun | First-run setup: data folder, first account, optional checklist |
| NetWorth | Total, assets vs. liabilities, change since check-in, contributions vs. growth, per-account sheet |
| CheckIn | Balance check-in with money in / out and direct transfers; withdraw-and-redeposit flag |
| ContributionRoom | TFSA, RRSP (shared with group RRSP), FHSA room; current vs. projected |
| SavingsPace | Now the Projection page: the next milestones and investments by year in today's dollars, sourced assumptions |
| Sheet, Figures, Controls | The primitives the screens are built from |

The mocks are in [`screens/`](screens/README.md), one folder per card.

Not yet mocked: history import preview, debt payoff detail, backups / export.

## Building with it

The shared stylesheet is `bundle.css` (classes prefixed `cfp-`, kept from the working name; every value a token). Wrap a screen in `.cfp`; tables are `.cfp-sheet`; amounts get `.cfp-num` plus `.is-neg`, `.is-pos` or `.is-pencil`. There is no JavaScript bundle yet: the previews are static HTML mocks.
