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

Use [Beads](https://github.com/gastownhall/beads) for task breakdown,
dependencies, progress, and handoffs once it's configured in this repo.
Until then, don't stockpile tasks elsewhere pretending it exists.

Link a Beads task to its GitHub issue when one exists. Don't mirror every
task — Beads holds the working detail, GitHub holds the human-facing
summary.

Durable project decisions go in repo docs (e.g. `docs/` or `README.md`),
not only in Beads. Beads is memory, not the source of truth for design.

## Privacy

This is a personal finance planner. **Never** store secrets or personal
financial data in either tracker, in commit messages, or in repo files.
Keep sample/fixture data synthetic.
