# Install

Prebuilt binaries ship on [GitHub Releases](https://github.com/symworx/symkit/releases)
(Linux, macOS, Windows). No Rust toolchain required.

```bash
# GitHub Release — pick the archive for your OS/arch, then:
tar -xzf symkit-*-unknown-linux-musl.tar.gz        # Linux
tar -xzf symkit-*-apple-darwin.tar.gz               # macOS
tar -xzf symkit-*-pc-windows-msvc.tar.gz            # Windows 10+ (tar.exe)

./symkit --help          # includes the primary flow
./symkit guide           # GitHub vs cargo vs clone, adapters, what to commit
```

Assets look like `symkit-<version>-<target>.tar.gz`:

| Target | Who |
|:-------|:----|
| `x86_64-unknown-linux-musl` | Linux x86_64 (static; no glibc pin) |
| `aarch64-unknown-linux-musl` | Linux ARM64 |
| `aarch64-apple-darwin` | macOS Apple Silicon |
| `x86_64-apple-darwin` | macOS Intel |
| `x86_64-pc-windows-msvc` | Windows x86_64 (`symkit.exe` in the archive) |

Each archive is the binary plus `LICENSE`. `SHA256SUMS` is attached to the
release. Optional provenance check (GitHub CLI):

```bash
gh attestation verify symkit-<version>-<target>.tar.gz --repo symworx/symkit
sha256sum -c SHA256SUMS
```

macOS Gatekeeper and Windows SmartScreen may warn on an unsigned download
(there is no Apple Developer ID / Authenticode cert on these builds). Open
via Finder/Explorer once, or `xattr -d com.apple.quarantine symkit` on macOS.

The binary embeds `catalog.yaml`, `core/`, `harnesses/`, and `policies/`.
Gitignored `*.tmp.yml` and `*.tmp.cedar` overlays are not embedded. The first run
that is **not** inside a checkout writes them under
`$XDG_DATA_HOME/symkit/<version>/` (or `~/.local/share/symkit/<version>/`;
`%LOCALAPPDATA%\symkit\<version>` on Windows).

## From crates.io (needs Rust)

```bash
cargo install --locked symkit
```

Same embed and extract path as the GitHub binary.

## From a clone

```bash
git clone https://github.com/symworx/symkit.git
cd symkit
./cli/symkit --help    # builds target/debug/symkit if needed
```

Running `symkit` from inside a checkout uses that tree, not the embed.
Override the checkout with `SYMKIT_ROOT`; override the cache parent
with `SYMKIT_DATA`.

## Trust

A GitHub Release binary is a compiled blob. Treat it like any other
CLI download: prefer the asset from [this repo's Releases
page](https://github.com/symworx/symkit/releases), check `SHA256SUMS`,
and use `gh attestation verify` if you want the build tied back to the
tag's Actions run.

That is the usual model for tools such as `gh` or `ripgrep`, not a
shortcut around crates.io. Compiling with `cargo install --locked
symkit` (or `./cli/symkit` from a clone) is the "build it yourself"
path. A compromised GitHub token or Actions workflow is the same
*class* of risk as a compromised crates.io publish token; attestations
and checksums make substitution harder to hide. We do not ship a
`curl | sh` installer.

## Education course (usual)

A full course repository (layout, identity, optional uv/Containerfile) is
[symworx/symcourse](https://github.com/symworx/symcourse). `symcourse new` runs
this installer for you:

```bash
# from a symcourse clone; --symkit points at this kit if it is not on PATH
./cli/symcourse new bio-101 \
  --course-number "BIO 101" --course-title "Intro Biology" \
  --symkit /path/to/symkit
```

That is equivalent to, on an existing course tree (no `--scaffold`):

```bash
symkit install /path/to/course --harness education --role instructor --docs slos --yes
```

`--docs slos` copies a faculty-owned SLO blank into `docs/` (or
`documents/` if that is the only docs tree) **only if the file is
missing**. `symcourse new` already writes `docs/slos.md` with course
code and title filled in; nested install will skip it. Use `--force` to
replace a kit-only blank, not a filled course file. `symkit show education` and
`symkit show research` list template ids (education: `slos`; research:
`aims`, `protocol`). `teaching` is a deprecated alias for `education`.

Sandbox network, filesystem, and MCP presets live in `policies/` at the
kit root. They are shared by every harness. They are a checklist, not a
Docker policy document and not a kit, and `--docs` does not copy them.
`catalog.yaml` combines them into use cases (`coursework`, `exam`,
`coursework-mcp`) for a learner and an instructor. `symkit policies`
prints that list. An admin transcribes the chosen row into Docker Home.
symkit does not apply it.

## New workspace (kit-only stubs, or other harnesses)

Folder stubs plus agent packs when you are **not** using symcourse:

```bash
symkit init /path/to/new-course \
  --harness education --role instructor --scaffold --docs slos --yes
symkit init /path/to/new-study \
  --harness research --role researcher --scaffold --docs aims --yes
```

Creates the directory if needed, copies the harness workspace template,
merges agent packs, writes the grok adapter, and updates `.gitignore`.
Do not pass `--scaffold` on a tree `symcourse` already created.

`--migration-docs` creates `migration-docs/` for legacy PDF/Word import
(instructor skill `migrate-course`). Dumps are gitignored. On a TTY,
education `init` asks unless you passed `--yes` or `--no-migration-docs`.

## Existing repo

```bash
symkit install /path/to/existing --harness research --role researcher --yes
symkit install /path/to/existing --harness research --role researcher \
  --docs aims --docs protocol --yes
```

Do not pass `--scaffold` onto a live tree unless you want folder stubs
(existing files are left alone unless `--force`). If both `docs/` and
`documents/` exist, pass `--docs-root docs` or `--docs-root documents`.

## Adapters

Harness `AGENTS.md` is written as `AGENTS-SYMKIT.md` (last pack wins). A
pointer is appended to `AGENTS.md`; existing `AGENTS.md` is never replaced.
Canonical trees also include `.agents/`. Adapters are mirrors:

```bash
symkit install DIR --harness education --role instructor --adapters all
symkit adapt DIR --adapters none   # does not delete existing vendor trees
```

Default: `grok` only. `--adapters all` also writes Codex and Kiro.

| Canonical | Codex path |
|:----------|:-----------|
| `.agents/skills/<name>/` | `.codex/skills/<name>/` |
| `.agents/agents/<name>.md` | `.codex/agents/<name>.toml` (native custom agent) |

Codex TOML agents carry `name`, `description`, and
`developer_instructions`. symkit does not set a model; the agent inherits
the parent session. Personal `.codex/agents/*.toml` files are kept.

`--adapters all` writes Kiro:

| Canonical | Kiro path |
|:----------|:----------|
| `.agents/rules/` | `.kiro/steering/symkit/` |
| `AGENTS-SYMKIT.md` | `.kiro/steering/symkit/AGENTS-SYMKIT.md` |
| `.agents/skills/<name>/` | `.kiro/skills/<name>/` |
| `.agents/agents/<name>.md` | `.kiro/agents/<name>.md` (adds `resources`; leaves `tools` unset) |

Files you already have under `.kiro/specs/`, `.kiro/hooks/`, `.kiro/settings/`,
and `.kiro/steering/` outside `symkit/` stay. A skill or agent you added
beside the managed names stays. The installer gitignores
`.kiro/steering/symkit/`, `.kiro/skills/`, and `.kiro/agents/`. It does not
gitignore the rest of `.kiro/`.

## User home (`--user`)

Install agents and skills into your home directory so a new Grok, Claude,
Codex, or Kiro session can use them without a per-repo install:

```bash
symkit install --user --harness engineering --role engineer --yes
symkit install --user --harness research --role researcher --yes
```

Each command adds one harness. Agents and skills accumulate. Reinstalling
a harness updates that harness only. Adapters default to `all`
(`--adapters` still wins): grok, claude, codex, and kiro. Files land in
`~/.agents/`, `~/.grok/`, `~/.claude/`, `~/.codex/`, and `~/.kiro/`.

Core rules (`data-handling`, `secrets`) are copied. Harness rules and
`AGENTS-SYMKIT.md` stay on the project install, where that written source
of truth lives. This command does not write `~/AGENTS.md`,
`~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md`, or `~/.gitignore`.

`--scaffold`, `--docs`, and `--migration-docs` stay on project installs.
`symkit init` does not take `--user`. A skill you already had under
`~/.grok/skills/` is left in place unless an earlier `--user` install
recorded that name. `--root` is a hidden alias. See
[root-install.md](root-install.md).

## User skills

Copy skill folders without installing a harness. This stays on `$HOME`.
A project tree stays on `symkit install` so a role still decides which
skills land there.

```bash
symkit export --user --skills all --yes
symkit export --user --skills write-tests,pre-merge-check --yes
symkit import --user --skills my-skill --yes
```

`export` reads `core/library/skills` and writes `~/.agents/skills/` plus
the user adapters (default: grok, claude, codex, and kiro). It does not
write agents, rules, or `AGENTS-SYMKIT.md`. A later export adds names.
It does not remove a skill you left off the list.

`import` reads `~/.agents/skills/`, then `~/.grok/skills/`, and writes
`core/library/skills/` in this kit. It does not commit.

Both take `--skills all` or a comma-separated list (`--skills` can be
repeated). `--dry-run` prints the plan. Pass `--yes` when stdin is not a
TTY. `uninstall --user --harness skills` removes exported names that no
harness install still records. A personal skill that was never recorded
stays.

## Uninstall

```bash
symkit uninstall /path/to/repo --yes
symkit uninstall --user --harness research --yes
symkit uninstall --user --yes
```

Uninstall reads `.symkit/state.yaml` and removes the skills, agents, and
rules that install recorded, plus the harness pointer and `AGENTS-SYMKIT.md`.
Scaffold folders, `--docs` files, and `migration-docs/` stay. A personal
skill that was never recorded stays, including under `~/.grok/skills/` on
a home install. `--dry-run` prints the plan and removes nothing.

## What not to do

- Do not run init/install, or Bedrock/Foundry export, against the symkit
  repo itself. `export DIR --to …` writes artifacts outside this repo
  ([export.md](export.md)). It does not deploy. `import --user --skills`
  is the command that writes `core/library/skills/`.
- Do not commit `.agents/`, `.grok/`, `.claude/`, `.codex/`, `.symkit/`,
  `.kiro/skills/`, `.kiro/agents/`, or `.kiro/steering/symkit/`.
- Do not push staff/instructor/ta packs to a student-visible branch.
- Do not pass `--scaffold` on a tree created by `symcourse`.
- Do not install education `--role instructor` and then `--role learner` on
  the same tree (learner prune strips instructor agents).
- Pack `docs/` (literacy, AI policy) do not overwrite existing files unless
  `--force`. Re-install still refreshes `.agents/`.
