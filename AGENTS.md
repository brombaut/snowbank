# AGENTS.md — Canadian Finance Planner

Canonical shared instructions for agents working in this repo. Mirror for
Claude Code lives at `CLAUDE.md` (symlink to this file).

## Private local context

If `AGENTS.local.md` exists, read it before starting work. It holds
private project context, is gitignored, and must never be committed,
pushed, or quoted in tracked files, commit messages, issues, or PRs.
(`CLAUDE.local.md` is a gitignored symlink to it, auto-loaded by Claude
Code.)

## Branching

Work and commit directly on `main` — no feature branches or PRs — until
the proof of concept (Alpha in `ROADMAP.md`) is done. This overrides any
default to branch first. The decision is reviewed when Alpha is done.

## Build and test

Design and stack: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

```bash
scripts/run.sh                            # build the UI, then serve UI + API on http://127.0.0.1:4310
cargo test                                # end-to-end scenarios (crates/server/tests)
(cd ui && npm run dev)                    # UI with hot reload; proxies /api to :4310

# A demo on its own data folder, with synthetic history (examples/demo):
SNOWBANK_DATA=~/snowbank-demo SNOWBANK_PORT=4311 scripts/run.sh
scripts/demo.sh http://127.0.0.1:4311
```

Data folder, schema contract, backups and restore: [`docs/DATA.md`](docs/DATA.md).
Import layouts: [`docs/IMPORT.md`](docs/IMPORT.md). UI screens follow the
mocks in [`docs/design/screens/`](docs/design/screens/README.md). Yearly
figures (CRA limits, projection assumptions) are data files in
`crates/engine/data/`, each naming its source.

Settings are environment variables: `SNOWBANK_DATA` (data folder,
default `~/.local/share/snowbank`), `SNOWBANK_BACKUPS` (default
`<data>/backups`), `SNOWBANK_PORT`. Write Svelte 5 syntax only (runes,
`onclick`, snippets); `svelte-check` fails the build otherwise. Schema
changes are new numbered files in `crates/storage/migrations/`, never
edits to existing ones.

After changing the API, regenerate the description:
`cargo run -p server -- openapi > docs/openapi.json`. `cargo test` fails
until it matches, and the UI's types (`ui/src/schema.d.ts`) are
generated from it on every UI build.

## Tracker split

Two trackers, two purposes — keep them clean.

### GitHub issues — human-facing

For high-level planning, ideas, and bug/issue reports. A human reads these.

Each issue: short title, brief context, desired outcome. For bugs, include
expected vs actual and a minimal repro where useful.

Do **not** post here: agent task dumps, verbose plans, logs, routine
progress, or work-in-progress chatter. Surface only meaningful decisions,
blockers needing human input, or outcomes.

When asked what issues or PRs are open on this repo, run a fresh full
listing (`gh-axi issue list` / `gh-axi pr list`) and report every result.
Don't answer from stale snapshots.

### Beads — agent working memory

Use [Beads](https://github.com/gastownhall/beads) (`bd`, issue prefix
`cfp`) for task breakdown, dependencies, progress, and handoffs. Usage is
in the managed block at the end of this file.

Beads syncs to its own private repository (`sync.remote` in
`.beads/config.yaml`), never to this one, which is public or about to be.

Link a Beads task to its GitHub issue when one exists. Don't mirror every
task — Beads holds the working detail, GitHub holds the human-facing
summary.

When a piece of work lands, add a dated line to **Progress** in
`ROADMAP.md` (and update the roadmap page, see Beads memories).

Durable project decisions go in repo docs (e.g. `docs/` or `README.md`),
not only in Beads. Beads is memory, not the source of truth for design.

## Privacy

This is a personal finance planner. **Never** store secrets or personal
financial data in either tracker, in commit messages, or in repo files.
Keep sample/fixture data synthetic.

<!-- BEGIN BEADS INTEGRATION v:1 profile:minimal hash:46cd31e7 -->
## Beads Issue Tracker

This project uses **bd (beads)** for issue tracking. Run `bd prime` to see full workflow context and commands.

### Quick Reference

```bash
bd ready              # Find available work
bd show <id>          # View issue details
bd update <id> --claim  # Claim work
bd close <id>         # Complete work
```

### Rules

- Use `bd` for ALL task tracking — do NOT use TodoWrite, TaskCreate, or markdown TODO lists
- Run `bd prime` for detailed command reference and session close protocol
- Use `bd remember` for persistent knowledge — do NOT use MEMORY.md files

**Architecture in one line:** issues live in a local Dolt DB; sync uses `refs/dolt/data` on your git remote; `.beads/issues.jsonl` is a passive export. See https://github.com/gastownhall/beads/blob/main/docs/core-concepts/sync-concepts.md for details and anti-patterns.

## Agent Context Profiles

The managed Beads block is task-tracking guidance, not permission to override repository, user, or orchestrator instructions.

- **Conservative (default)**: Use `bd` for task tracking. Do not run git commits, git pushes, or Dolt remote sync unless explicitly asked. At handoff, report changed files, validation, and suggested next commands.
- **Minimal**: Keep tool instruction files as pointers to `bd prime`; use the same conservative git policy unless active instructions say otherwise.
- **Team-maintainer**: Only when the repository explicitly opts in, agents may close beads, run quality gates, commit, and push as part of session close. A current "do not commit" or "do not push" instruction still wins.

## Session Completion

This protocol applies when ending a Beads implementation workflow. It is subordinate to explicit user, repository, and orchestrator instructions.

1. **File issues for remaining work** - Create beads for anything that needs follow-up
2. **Run quality gates** (if code changed) - Tests, linters, builds
3. **Update issue status** - Close finished work, update in-progress items
4. **Handle git/sync by active profile**:
   ```bash
   # Conservative/minimal/default: report status and proposed commands; wait for approval.
   git status

   # Team-maintainer opt-in only, unless current instructions forbid it:
   git pull --rebase
   bd dolt push
   git push
   git status
   ```
5. **Hand off** - Summarize changes, validation, issue status, and any blocked sync/commit/push step

**Critical rules:**
- Explicit user or orchestrator instructions override this Beads block.
- Do not commit or push without clear authority from the active profile or the current user request.
- If a required sync or push is blocked, stop and report the exact command and error.
<!-- END BEADS INTEGRATION -->
