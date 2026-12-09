// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Top-level help copy. Keep this aligned with README.md and docs/install.md.

/// Shown after the command list on `symkit`, `symkit help`, `-h`, and `--help`.
pub const AFTER_HELP: &str = "\
FLOW
  1. list / show     pick a harness and role
  2. init DIR        new workspace  (add --scaffold for folder stubs)
     install DIR     existing repo  (pass --scaffold only if you want stubs)
                     --docs ID      copy a catalogued blank (slos, aims, …)
                     --migration-docs  local PDF/DOCX dump dir (education)
  3. Read the preview. Nothing is committed.
  4. In the target: git status. Commit public / student-safe paths only.

EXAMPLES
  cargo install --locked symkit # or GitHub Release / ./cli/symkit
  symkit list
  symkit show education
  symkit policies
  symkit policies coursework
  symkit init ~/course --harness education --role instructor --scaffold --docs slos
  symkit install ~/study --harness research --role researcher --docs aims --docs protocol
  symkit install --user --harness engineering --role engineer
  symkit uninstall --user
  symkit uninstall ~/study
  symkit export ~/out --to all --harness education --role instructor
  symkit export --user --skills all
  symkit import --user --skills NAME

WRITES   AGENTS-SYMKIT.md (harness, last pack wins), AGENTS.md pointer
         (never replaces existing), .agents/, pack docs/, vendor adapters
         (default: grok), additive .gitignore, .symkit/state.yaml
USER     install --user   agents and skills into $HOME (.grok .claude .agents .codex .kiro)
EXPORT   symkit export DIR --to bedrock|foundry|all
         one role, one pack, one harness, or --all (every active role)
POLICIES symkit policies [USE_CASE]
         shared presets and learner/instructor combinations. Not installed.
SKILLS   symkit export --user --skills all|NAME[,NAME]
         symkit import --user --skills all|NAME[,NAME]
         skill folders only, to or from $HOME. Not a project install.
SKIPS    git commit, network, installing or Bedrock/Foundry export into this kit repo

  Full flow:  symkit guide
  Install:    docs/install.md
";

/// Slightly fuller picture for `symkit guide`.
pub fn guide() -> String {
    format!(
        "\
symkit {} — install agent harnesses into another repo

WHAT THIS IS
  A catalog-driven installer. You pick a harness (domain) and a role
  (who you are). It copies harness AGENTS.md to AGENTS-SYMKIT.md,
  appends a pointer on AGENTS.md (never replaces it), and copies rules,
  skills, and optional workspace stubs into a target directory. It does
  not commit, push, or talk to the network.

HOW TO GET THE BINARY
  GitHub Release           # https://github.com/symworx/symkit/releases
                           # Linux / macOS / Windows archives; no Rust
                           # toolchain. SHA256SUMS on the release; optional:
                           #   gh attestation verify FILE --repo symworx/symkit
  cargo install --locked symkit
                           # compile from crates.io (needs Rust)
  ./cli/symkit …           # from a clone; uses that checkout

  Release binaries and cargo install both embed catalog, harnesses, and policies/;
  first run extracts them to $XDG_DATA_HOME/symkit/<version>/ (or
  %LOCALAPPDATA%\\symkit\\<version> on Windows). Running from inside a
  checkout uses the files on disk, not the embed. Set SYMKIT_ROOT to
  force a checkout. Set SYMKIT_DATA to change the extract parent.

PRIMARY FLOW
  symkit list                         # harnesses and default roles
  symkit show <harness>               # packs, roles, skills, may_spawn, aliases
  symkit init <dir> --harness … --role … [--scaffold]
  symkit install <dir> --harness … --role …
  symkit install --user --harness … --role …
  symkit uninstall <dir> | symkit uninstall --user [--harness H]

  init     creates the directory if needed; asks on a TTY for missing
           target / harness / role / scaffold.
  install  requires an existing directory and --harness.
           --user installs into $HOME (no directory argument).
           Several harnesses can be installed. Agents and skills
           accumulate. Harness rules and the overlay stay on the project.
           Core rules (data-handling, secrets) are written at home.
           That mode defaults adapters to all and writes ~/.grok,
           ~/.claude, ~/.agents, ~/.codex, and ~/.kiro.

  Preview always prints. Confirm, or pass --yes. --dry-run exits after
  the preview. --force overwrites existing scaffold files and --docs copies.

  --docs <id> copies a catalogued faculty-owned blank into docs/ or
  documents/ (detected; --docs-root if both exist). Copy-if-missing unless
  --force. symkit show <harness> lists ids. Sandbox policy presets live
  in policies/. They are a checklist an admin transcribes, not a
  harness, a kit, or a --docs copy.

ADAPTERS
  Canonical trees are AGENTS-SYMKIT.md + .agents/ (+ docs/). AGENTS.md
  is the repo's file: a pointer is appended, never replaced.
  Default adapter: grok (.grok/). --adapters all|none|grok,claude,codex,kiro
  Kiro writes .kiro/skills/, .kiro/agents/, and .kiro/steering/symkit/
  (rules plus the harness overlay). Specs, hooks, and other steering
  files already in .kiro/ stay. adapt DIR rewrites vendor mirrors only;
  --adapters none does not delete trees already on disk.

WHAT TO COMMIT IN THE TARGET
  Usually yes:  AGENTS.md (repo rules + pointer), AGENTS-SYMKIT.md
                (harness defaults), docs/ literacy or aims, --docs blanks
                (slos.md, aims.md, …), workspace stubs (assignments/, …)
  Usually no:   .agents/, .grok/, .claude/, .codex/, .symkit/,
                .kiro/skills/, .kiro/agents/, .kiro/steering/symkit/
  Education:    staff / instructor / ta packs stay off student-facing git.

ONE HARNESS PER PROJECT
  Mixing on a repo prints a warning. Extra in-catalog packs: --also <pack>.
  --pack replaces the role's pack list and does not apply role skills.
  Do not install education --role instructor then --role learner on one tree.
  `teaching` is a deprecated alias for `education`.
  --user is a home menu: each harness keeps its agents and skills.
  Reinstalling a harness updates that harness only.
  uninstall --user --harness H removes one. uninstall --user removes all.

COURSE REPOS
  Usual course path: csymd/symcourse new (it runs this installer;
  --symkit PATH if not on PATH). Do not pass --scaffold on that tree.
  Kit-only folder stubs: init --scaffold.
  --migration-docs: local PDF/DOCX dump dir (migrate-course skill).

EXPORT
  symkit export DIR --to bedrock|foundry|all --harness H [--role R | --pack P]
  symkit export DIR --to all --all
  Reviewable Bedrock AgentCore and Foundry prompt files. No deploy and
  no chosen model. --all writes one artifact per active role. --to all
  means both targets. --pack includes core rules and always-on skills,
  not role skills. See docs/export.md.

SKILLS
  symkit export --user --skills all
  symkit export --user --skills write-tests,pre-merge-check
  symkit import --user --skills my-skill
  Skill folders only. export writes $HOME (.agents, and grok claude
  codex kiro unless --adapters says otherwise). import reads
  ~/.agents/skills, then ~/.grok/skills, and writes the kit library.
  No agents, rules, or project tree. A partial export adds skills.
  uninstall --user --harness skills removes exported names that no
  harness install still records.

MORE
  docs/install.md    user how-to
  docs/ux.md         preview / merge / privilege
  catalog.yaml       harnesses, roles, adapters
",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_help_points_at_the_flow() {
        for needle in [
            "FLOW",
            "symkit list",
            "symkit init",
            "symkit guide",
            "symkit export",
            "Nothing is committed",
        ] {
            assert!(AFTER_HELP.contains(needle), "after_help missing {needle:?}");
        }
    }

    #[test]
    fn guide_covers_cargo_install_and_checkout() {
        let g = guide();
        for needle in [
            "cargo install",
            "GitHub Release",
            "SYMKIT_ROOT",
            "init",
            "install",
            "staff / instructor / ta",
            "--also",
            "--docs",
            "symcourse",
            "--symkit",
            "migration-docs",
            "EXPORT",
            "docs/export.md",
        ] {
            assert!(g.contains(needle), "guide missing {needle:?}");
        }
    }
}
