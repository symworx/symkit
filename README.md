# symkit

**agentic harnesses** designed for educational purposes but available for all...

Edit content once under `harnesses/`. Install into an education, research, experiment, product, creative, performance, or engineering repo so Grok,
Claude Code, Codex, Kiro, and similar tools share the same
policies via thin path adapters.

Provided via the cSYMd lab. 

## Quick start

```bash
# GitHub Release (no Rust toolchain): pick your OS/arch from
# https://github.com/symworx/symkit/releases
# crates.io (needs Rust; same embed)
cargo install --locked symkit
symkit --help
symkit guide

# From a clone of this repo
./cli/symkit list
./cli/symkit show education
 
# Education course (usual): csymd/symcourse new calls this installer
#   ./cli/symcourse new bio-101 --course-number "BIO 101" --course-title "…" \
#     --symkit /path/to/this/checkout
# Equivalent, on an existing course tree (no --scaffold):
symkit install /path/to/course --harness education --role instructor --docs slos

# Kit-only education stubs, or any other harness (not a full course image)
symkit init /path/to/new-study \
  --harness research --role researcher --scaffold --docs aims
```

The installer **does not commit**. Review the target, then commit only
student-safe / public paths.

## Layout

```text
src/                  Rust installer (catalog, merge, adapters)
core/rules/           always-on rules copied into every target
core/library/skills/  skill bodies; catalog.yaml assigns them to roles
harnesses/
  ai/                 model-run and evaluation scaffolding
  creative/           voice, naming, copy, asset briefs
  comedy/             bits from a written premise; role: comedian, leaf: dadbot
  engineering/        software implementation and tests; role: engineer
  performance/        exercise physiology + biomechanics; role: coach
  finance/            planning and tax from a written record; roles: advisor, CPA
  legal/              matter work from a written record; roles: lawyer, paralegal
  product/            PRDs, roadmap, shipping notes
  research/           experiment tracking, reproducibility, paper layout
  education/          course templates, staff/learner agents (`teaching` is a deprecated alias)
  characters/         seasonal visitor voices for a child; one role, one chat
  household/          year-round voices for a child; one role, one chat
cli/symkit            shim → target/debug/symkit
examples/             how to add a custom overlay
```

`catalog.yaml` is the source of truth for harnesses, packages, roles, and adapters.

## Commands

| Command | Purpose |
|:--------|:--------|
| `symkit list` | Harnesses, roles, pack summaries |
| `symkit show <harness>` | Role matrix and on-disk paths |
| `symkit init [dir]` | Create or activate a workspace |
| `symkit install <dir>` | Install packs into an existing repo |
| `symkit install --user` | Install agents and skills into `$HOME` (several harnesses) |
| `symkit adapt <dir>` | Rewrite vendor adapters only |
| `symkit export <dir>` | Bedrock AgentCore and Foundry artifacts (no deploy) |
| `symkit export --user --skills all` | Copy library skills into `$HOME` (skills only) |
| `symkit import --user --skills NAME` | Copy a `$HOME` skill into the kit library |
| `symkit guide` | Big-picture flow, cargo vs clone, what to commit |
| `symkit help` | Same usage text as `symkit --help` |

Adapters default to **grok**. Harness `AGENTS.md` lands in `AGENTS-SYMKIT.md`
(last pack wins). A pointer is appended to `AGENTS.md`; an existing file is
never replaced. Canonical trees also include `.agents/` (+ `docs/`). Use
`--adapters all` or `--adapters none`.

## Education roles

| Role | Installs | Student-facing git? |
|:-----|:---------|:--------------------|
| `instructor` / `faculty` | shared + staff + instructor | No (staff packs are local) |
| `ta` | shared + staff + ta (prunes instructor-only skills) | No |
| `learner` | shared + learner literacy/skills | Docs yes; `.agents/` usually no |
| `materials` | shared only | Optional yes |

Do not stack a full faculty tree and a full learner tree unless you pass both
explicitly (`--pack` / `--also`). Do not install `--role instructor` and then
`--role learner` on the same tree (learner prune strips instructor agents).

## Education courses and symcourse

[symworx/symcourse](https://github.com/symworx/symcourse) owns **course runtime**
(folders, identity, optional uv/Containerfile). This kit owns **agent packs**.

The common course path is `symcourse new`, which runs
`symkit install … --harness education --role instructor --docs slos` (no `--scaffold`). Pass
`--symkit` to that command if this binary is not on `PATH`.
`teaching` is a deprecated alias for the `education` harness.

`symkit init --scaffold` is for kit-only folder stubs or other harnesses
(research, engineering, …). Do not pass `--scaffold` on a `symcourse` tree.

`--migration-docs` (education `init` asks on a TTY) creates `migration-docs/`
for legacy PDF/Word files. Convert with instructor skill `migrate-course`.
Dumps stay gitignored.

## What to commit in a target repo

**Usually commit:** `AGENTS.md` (repo rules plus the harness pointer),
`AGENTS-SYMKIT.md` (harness defaults), `docs/` literacy guides, faculty-owned
blanks from `--docs` (`docs/slos.md`, `docs/aims.md`, …), workspace
scaffold (`assignments/`, `analysis/`, …).

**Usually do not commit:** `.agents/`, `.grok/`, `.claude/`, `.codex/`, `.symkit/`,
`.kiro/skills/`, `.kiro/agents/`, or `.kiro/steering/symkit/`.
The installer adds those patterns to the target `.gitignore`. The rest of
`.kiro/` (specs, hooks, other steering) stays committable.

Staff, instructor, and TA packs must not land on student-visible branches.

## Tests

```bash
cargo test
./tests/smoke.sh
```

CI tests require a Rust toolchain. `./cli/symkit` builds the debug binary if
needed. End users can install a GitHub Release binary instead (see
[docs/install.md](docs/install.md)).

GitHub Release binaries and `cargo install --locked symkit` both embed the
catalog, harness trees, and `policies/`. Outside a checkout, the CLI extracts them to
`$XDG_DATA_HOME/symkit/<version>/`. Set `SYMKIT_ROOT` to force a checkout.

## Contributing

- [CONTRIBUTING.md](CONTRIBUTING.md) — how to send changes
- [DEVELOPMENT.md](DEVELOPMENT.md) — how to extend the kit
- [AGENTS.md](AGENTS.md) — guidelines for agentic tools working *in this repo*

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).

Copyright (c) 2026, Nathaniel T. Berry.
