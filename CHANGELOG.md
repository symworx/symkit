# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- While the NORAD Santa Tracker is live, Santa does not take a visit. After it closes he stays unavailable through the end of the year. The head elf still opens.
- Santa and Levi ask once if the child has an elf, and ask its name only if the answer is yes. Levi says he is the head elf in his first hello.
- The story lookout is not NORAD. It does not claim to be the command center.
- Santa's chat is a live internet connection to the North Pole. If a child asks whether they will get a present, he says he makes no promises and they will have to wait and see.

### Added

- The Codex adapter converts installed `.agents/agents/*.md` files into native `.codex/agents/<name>.toml` custom agents. Skills stay in `SKILL.md` format. Pruning and uninstall remove managed Codex agents and leave personal TOML files alone.
- Characters role for the public tracker page. It opens only while that page is up and Santa is on the move, shares the public link once, and says it is not NORAD. Otherwise the run stops.

## [0.6.1] - 2026-12-20

### Changed

### Added

- `containers/chat/` runs one exported persona in a local Ollama
  container (`nemotron-3.5-bolt:e2b` by default). Weights stay in the
  `symkit-ollama` volume. The image does not contain them, and the
  API port is not published.
  `./containers/chat/run characters santa`
- Characters and household harnesses. One role is one chat for a child:
  `santa`, `head-elf`, `easter-bunny`, `tooth-fairy`, and `storyteller`,
  `au-pair`, `mr-fix-it`. Each role installs shared limits plus that
  voice, and prunes the peers. `materials` is the limits with no
  character. No workspace scaffold. `check-citations` still copies,
  because it is always-on; leave it unattached when you deploy.
- `write-irb` on the research `researcher` role. Drafts an initial
  human-subjects submission, or a modification, renewal, incident, or
  closure, from the written protocol. The institution's IRB system
  remains the submission.

## [0.6.0] - 2026-12-09

### Changed

### Added

- Shared sandbox presets in `policies/` (`network-false` /
  `network-true`, and the same pair for filesystem and MCP). 
- `catalog.yaml` `policies.use_cases` names learner and instructor
  combinations (`coursework`, `exam`, `coursework-mcp`). `symkit
  policies` prints them. 

## [0.5.1] - 2026-12-04

### Changed

### Added

- `symkit export --user --skills all|NAME[,NAME]` copies library skills
  into `$HOME` (skills only; adapters default to all). `symkit import
  --user --skills …` copies them from `$HOME` into the kit library.
  A project tree is not a target. `uninstall --user --harness skills`
  removes exported names that no harness install still records.
- `pre-merge-check` and `release-review` on engineering `engineer` / `swe`.
  `pre-merge-check` runs before a feature branch merges to the default
  branch. `release-review` runs before a release branch merges or a
  release is cut. `materials` does not get either skill.

## [0.5.0] - 2026-12-03

### Changed

- Export names drop a repeated `{harness}-` prefix (`performance_coach`,
  `creative_director`, `product_manager`). `--harness` and `--all` write one
  artifact when role ids install the same packages, skills, may_spawn list,
  and prune list, using the longer id. `--role` with a short alias writes
  that same artifact.

### Added

- Kiro adapter. `--adapter kiro` and `--adapters all` write
  `.kiro/skills/`, `.kiro/agents/` (with `resources`, `tools` left unset),
  and `.kiro/steering/symkit/` (rules plus the harness overlay). A project
  install still defaults to grok. `install --user` includes kiro with the
  other adapters. Specs, hooks, settings, and steering files outside
  `symkit/` are left in place.
  Gitignore covers the three symkit-owned slices, not all of `.kiro/`.
  `KIRO_HOME` gets the same `--user` warning as `GROK_HOME` and `CODEX_HOME`.
- `symkit install --user` is the home install. `--root` still works and is
  hidden. Several harnesses can be installed: agents and skills accumulate,
  and reinstalling a harness updates that harness only. Core rules
  (`data-handling`, `secrets`) are copied. Harness rules and the overlay
  stay on the project. `uninstall --user --harness H` removes one harness.
  `uninstall --user` removes every home install. **This is a breaking change.**
- `symkit help` prints the same usage text as `symkit --help`.
- `symkit export` writes reviewable Amazon Bedrock AgentCore and Microsoft
  Foundry artifacts. One role, one pack, every role of a harness, or `--all`
  for every active role (one artifact each, not one merged agent). `--to all`
  writes both targets. Model, execution role, and tool connections are left
  unset. See [docs/export.md](docs/export.md).

## [0.4.0] - 2026-10-29

### Added

- Comedy harness. `comedian` (default) writes across standup forms and
  may spawn `dadbot` for non-vulgar dad jokes. There is no dadbot
  role. `materials` prunes both agents.
- Legal harness. `lawyer` (default) installs the lawyer session and
  may spawn `paralegal` and `law-clerk`. `paralegal` installs the
  paralegal session and `law-clerk`, and prunes `lawyer`. There is
  no law-clerk role. Drafts do not take the place of a licensed
  attorney. `materials` prunes all three agents.
- `symkit install --root` installs a harness into `$HOME`
  (`%USERPROFILE%` on Windows) so Grok, Claude, and Codex load it in
  every session. Adapters default to `grok claude codex`. The harness
  overlay is `~/.grok/rules/AGENTS-SYMKIT.md`, `~/.claude/CLAUDE.md`,
  and `~/.codex/AGENTS.md`. `--scaffold`, `--docs`, and
  `--migration-docs` stay on project installs. `init` does not take
  `--root`.
- `symkit uninstall` removes the skills, agents, rules, harness
  pointer, and `AGENTS-SYMKIT.md` recorded in
  `.symkit/state.yaml`. `symkit uninstall --root` does the same for
  the home install. 
  

### Changed

- Install state now includes `managed_skills`, `managed_agents`, and
  `managed_rules`. Root reinstall prunes only names from that list. A
  project state file from before this list still uninstalls by
  removing the recorded agent trees. A home state file without the
  list is refused.

## [0.3.1] - 2026-10-26

### Added

- Finance harness. `financial-advisor` and `cpa` are peer personas
  (alias `fa`). Both may spawn `bookkeeper` and
  `file-reviewer`. Drafts do not take the place of a licensed
  financial advisor or a certified public accountant. `materials`
  prunes the personas and both leaves.

### Changed

- Harness `teaching` is now `education`. `teaching` remains a
  deprecated alias: `list` and `show` accept it, install warns, and
  `.symkit/state.yaml` records `education`. The tree is
  `harnesses/education/`.
- Learner agent: a request to complete or write graded work starts in
  `check-understanding` and waits for the student's
  attempt. `lab-tutor` does not hand over the graded
  solution. `create-and-revise-docs` revises only prose the student
  already wrote.

## [0.3.0] - 2026-10-26

### Added

- Role field `may_spawn`. Performance `coach` (and
  `performance-coach`) may spawn `analyst`. Research `researcher` may
  spawn `reviewer`. Creative `creative-director` (and `creative`) may
  spawn `copywriter` and `editor`.  Teaching `instructor` (and
  `faculty`) may spawn `materials-author`.  Those four sessions also
  receive the `delegate` skill. Install refuses a missing agent file,
  a role that would leave that file behind, and a role that both
  spawns and prunes the name. `materials` prunes the role agent and
  its specialist.

### Changed

- Skill `repro-check` is now `reproducibility-check`. `repro-check`
  remains a deprecated alias: listing it installs
  `reproducibility-check` and prunes a leftover `repro-check`
  directory.
- GitHub Flow: default branch is `worx`; releases are tags on `worx`
  (no `stage` / `main` promotion).

## [0.2.1] - 2026-09-17
### Added

- Teaching instructor/faculty skill `migrate-course`: convert local
  PDF/Word dumps in `migration-docs/` to markdown. `--migration-docs`
  creates that dir (TTY ask on teaching `init` unless `--yes`). Dumps
  are gitignored; `README.md` may be tracked.

### Changed

- Copyright holder updated to Nathaniel T. Berry
- Repository URLs updated from `github.com/csymd` to
  `github.com/symworx`
- `docs/slos.md` on a **symcourse** tree is written by the course
  scaffold (code + title filled in). `--docs slos` still copies a
  blank only when the file is missing (kit-only teaching stubs).
- Teaching docs state the split with
  [symworx/symcourse](https://github.com/symworx/symcourse): this kit
  installs agent packs (`--docs slos`); course runtime and identity
  are a different tool. Do not pass `--scaffold` on a `symcourse`
  tree. Do not follow an instructor install with a learner install on
  the same tree.
- Pack `docs/` merge is copy-if-missing unless `--force` (same as
  `--docs` and `--scaffold`). `.agents/` still overwrites. Teaching
  `--scaffold` includes a short `docs/ai-what-to-expect.md` stub.
- README / install / teaching harness docs lead with `symcourse new`
  as the usual teaching path (`symkit install`, no `--scaffold`).
- Teaching shared rules and `release-materials` no longer ask for
  student-facing release notes. Learner packs stay learning-focused;
  shipping checks remain faculty-only.


## [0.2.0] - 2026-09-02

### Added

- Install writes harness `AGENTS.md` to `AGENTS-SYMKIT.md` and appends
  a pointer on `AGENTS.md`. Existing `AGENTS.md` is never replaced.
- `--docs <id>` copies catalogued faculty-owned blanks into `docs/` or
  `documents/` (copy-if-missing unless `--force`). Teaching: `slos`.
  Research: `aims`, `protocol`. `symkit show` lists ids.

### Changed


## [0.1.2] - 2026-08-22

### Added

- GitHub Release assets: prebuilt `symkit` binaries for Linux (musl
  x86_64 and aarch64), macOS (x86_64 and Apple Silicon), and Windows
  (x86_64), plus `SHA256SUMS` and GitHub artifact attestations.

### Changed

- Install docs and `symkit guide` lead with GitHub Release binaries;
  crates.io remains the compile-from-source path (`cargo install
  --locked symkit`).

## [0.1.1] - 2026-08-17

### Added

- `symkit --help` prints a short FLOW / EXAMPLES / WRITES block.
- `symkit guide` covers cargo install vs clone, adapters, and what to
  commit.
- Flag help on `init`, `install`, and `adapt`.
- `write-docs` library skill; assigned to engineering `engineer` /
  `swe`.

### Changed

- Research packs treat an existing tree as the layout source
  (`study-layout`, `repro-check`, research `AGENTS.md`).
- Teaching `course-materials` rule states what to commit; overlay
  example ships a stub rule.
- Engineering `match-repo` forbids a parallel `src/` / test tree.

---

## [0.1.0] - 2026-08-15

### Added

- Initial release.
- Provides an initial pass at key agents for education as well as
  engineering, creative, research, and product management.
- A long list of common skills; some unique to one agent harness and
  some shared across multiple agent harnesses.
  
### Notes

- Pushing a an early release ... we expect bugs, but hope to keep
  iterating on this to help provide an easy framework for newcomers
  (and experienced users) to set up new harnesses...

---

## Version Links

[0.6.1]: https://github.com/symworx/symkit/releases/tag/v0.6.1
[0.6.0]: https://github.com/symworx/symkit/releases/tag/v0.6.0
[0.5.1]: https://github.com/symworx/symkit/releases/tag/v0.5.1
[0.5.0]: https://github.com/symworx/symkit/releases/tag/v0.5.0
[0.4.0]: https://github.com/symworx/symkit/releases/tag/v0.4.0
[0.3.1]: https://github.com/symworx/symkit/releases/tag/v0.3.1
[0.3.0]: https://github.com/symworx/symkit/releases/tag/v0.3.0
[0.2.1]: https://github.com/symworx/symkit/releases/tag/v0.2.1
[0.2.0]: https://github.com/symworx/symkit/releases/tag/v0.2.0
[0.1.2]: https://github.com/symworx/symkit/releases/tag/v0.1.2
[0.1.1]: https://github.com/symworx/symkit/releases/tag/v0.1.1
[0.1.0]: https://github.com/symworx/symkit/releases/tag/v0.1.0
