# AGENTS.md — symkit development guidelines

This file contains instructions for agentic development tools working **in
this repository** (the kit itself). It is not a harness package and is not
installed into target repos.

All changes must be owned by the human contributor, who is responsible for
reviewing, explaining, and maintaining the work.

Harness-specific agent files (`harnesses/*/packages/*/AGENTS.md`) are content
that gets copied into *other* projects. Edit those when changing what a
target receives. Edit **this** file when changing how we develop the kit.

## Project overview

symkit is a **content + installer** kit, not an application server.

- **Canonical content:** `harnesses/<name>/packages/` (`AGENTS.md`,
  `.agents/{rules,skills,agents}`, `docs/`)
- **Sandbox policies:** `policies/` (shared presets; not a harness, not a kit)
- **Engine:** Rust crate (`src/`) + `catalog.yaml`
- **Front door:** `cli/symkit` shim → `target/debug/symkit`
  (`list`, `show`, `init`, `install`, `adapt`, `export`)
- **Adapters:** optional mirrors of `.agents/` into `.grok/`, `.claude/`,
  `.codex/`, and `.kiro/` (default: grok; `all` includes kiro)

## Development focus

Keep the installer catalog-driven and the education/research/ai harnesses
honest about what they install. Course **runtime** and identity (uv,
Containerfile, org overlays) belong in `csymd/symcourse`, not new
`symkit` flags. `--scaffold` is folder stubs only.

### Do not break

- `catalog.yaml` is the source of truth. No new hardcoded harness, role, or
  course IDs in `src/`.
- Preview before write. Never commit or push from the installer.
- Refuse `init` / `install` when the target *is* this repo.
- Refuse `export` when the destination is this repo or a path inside it.
- Privilege is **pack-based**: TA installs prune instructor-only skills;
  learner installs must not drop staff trees onto disk.
- Pack `AGENTS.md` in a target is `AGENTS-SYMKIT.md` (last pack wins). A
  pointer is appended to `AGENTS.md`; existing `AGENTS.md` is never replaced.
  `.agents/` and `docs/` merge.
- Default adapters: **grok only**. `--adapters none` writes no vendor trees.
- Scaffold does not overwrite existing files unless `--force`.
- Gitignore in the target is **additive** (marker block for `.agents/`,
  `.grok/`, `.claude/`, `.codex/`, `.kiro/skills/`, `.kiro/agents/`,
  `.kiro/steering/symkit/`, `.symkit/`). Do not gitignore all of `.kiro/`.

### Working style

- Prefer incremental, working changes. Get `./tests/smoke.sh` green.
- Avoid over-engineering: no plugin marketplace, no npm/pip publish, no
  web UI in v1.
- Keep package `AGENTS.md` short. Long procedures belong in `SKILL.md`.
- One harness per project target (warn if a second is installed). A
  `--user` home install can hold several harnesses: agents and skills
  accumulate, and a reinstall updates that harness only. Harness rules
  and the overlay stay on the project. Do not merge two harnesses into
  one agent or one `AGENTS-SYMKIT.md`.
- Copyright headers: engine (`src/`, CLI) and pack-owned installed content
  (`AGENTS-SYMKIT.md` from package `AGENTS.md`, `.agents/`, pack `docs/`,
  `core/rules/`, `core/library/skills/`). Not on workspace stubs, the
  `AGENTS.md` pointer block, or kit-internal README/docs. See DEVELOPMENT.md.

## Development commands

```bash
cargo +nightly fmt
cargo test
cargo clippy -- -D warnings
./cli/symkit list
./cli/symkit show education
./tests/smoke.sh
```

Requires rustup with **stable** (build/clippy/test) and **nightly**
(`rustfmt`). See [DEVELOPMENT.md](DEVELOPMENT.md).

## When to ask vs. when to just do it

**Ask first when:**

- Changing CLI flag semantics or default adapters
- Changing prune policy or `student_safe` meaning
- Adding a new harness or renaming an existing one
- Introducing a language, test runner, or package manager
- Retrofitting existing lab repos (sleep-study, llm-revision-dynamics, etc.)

**Just implement when:**

- Bug fixes that match documented intent
- Docs that describe the system as it exists
- New skills/rules inside an existing package
- Smoke-test coverage for a behavior you already changed

## File locations of note

| Path | Role |
|:-----|:-----|
| [`catalog.yaml`](catalog.yaml) | Harnesses, packs, roles, prune, adapters, `--docs` templates |
| [`src/catalog.rs`](src/catalog.rs) | Load + resolve |
| [`src/install.rs`](src/install.rs) | Scaffold, merge, prune, state |
| [`src/export/`](src/export/) | Bedrock AgentCore and Foundry artifacts |
| [`src/adapters.rs`](src/adapters.rs) | Vendor mirrors |
| [`src/main.rs`](src/main.rs) | clap CLI |
| [`cli/symkit`](cli/symkit) | Shim that builds/execs the debug binary |
| [`core/rules/`](core/rules/) | Always installed (`data-handling`, `secrets`) |
| [`core/library/skills/`](core/library/skills/) | Skill bodies; `catalog.yaml` assigns them to roles |
| [`tests/smoke.sh`](tests/smoke.sh) | Integration gate |
| [`docs/authoring-a-harness.md`](docs/authoring-a-harness.md) | How to add a harness |
| [`policies/`](policies/) | Shared sandbox presets (network, filesystem, MCP). Not a kit. |

## Content rules (harness packages)

- Education faculty packs (`staff`, `instructor`, `ta`) are **not**
  student-safe. Do not weaken the warnings.
- Learner literacy is a separate pack. Do not stack full faculty + full
  learner trees unless the human passed `--also` / `--pack`.
- Research: written aims / protocol / SAP are the source of scientific
  truth. Do not invent endpoints, n, or effect sizes in skills or rules.
- AI experiments: config is the source of truth. Do not invent metrics or
  “we ran this.”
- Performance: written program and recorded trials are the source of truth.
  Do not invent loads, kinematics, or clinical advice.
- Engineering: existing code, tests, and lockfiles are the source of truth.
  Do not invent a second stack or claim tests passed if they did not run.
- Legal: the engagement, `docs/matter/`, and the record are the source
  of truth. Do not invent facts, authorities, deadlines, or holdings.
  Drafts do not take the place of a licensed attorney.
- Comedy: the premise, `docs/room/`, and the bits already in the repo
  are the source of truth. Do not invent laughs or that a bit was
  performed. Dadbot stays on non-vulgar dad jokes.
- Characters and household: one role is one chat. A parent line wins. Do not
  promise a gift, a visit, medicine, or a punishment. Do not collect a
  child's name, address, or school.
- If a target repo documents SymWorx (or another shared kernel), **wrap
  it** — do not reimplement those algorithms inside a harness.

## Data and secrets

Follow `core/rules/data-handling.md` and `core/rules/secrets.md`. Never
commit credentials, PHI, DUA-restricted extracts, or `.env` files. Public
samples only under paths like `data/public/`.

## Related docs

- [CONTRIBUTING.md](CONTRIBUTING.md) — how humans send changes
- [DEVELOPMENT.md](DEVELOPMENT.md) — commands, layout, branch model
- [README.md](README.md) — user-facing overview

---

When you start a new session, read this file and respect the catalog-driven
install rules above.
