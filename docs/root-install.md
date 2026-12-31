# User install (`--user`)

`symkit install --user` installs into `$HOME` (`%USERPROFILE%` on Windows).
Grok, Claude, Codex, and Kiro then see those agents and skills in every
session. `--root` is a hidden alias for the same flag. Project `install`,
`init`, and `adapt` are unchanged.

```bash
symkit install --user --harness engineering --role engineer --yes
symkit install --user --harness research --role researcher --yes
```

The second command adds research. It does not remove the engineering
agents or skills. One role per harness: installing `engineering` again
with `--role materials` updates engineering and leaves research in place.

`--harness`, `--role`, `--pack`, `--also`, `--adapters`, `--adapter`,
`--adapters-all`, `--no-prune`, `--yes`, `--dry-run`, and `--force` work
as they do on a project. Do not pass a directory together with `--user`.

When you omit the adapter flags, `--user` selects `grok`, `claude`,
`codex`, and `kiro`. An explicit set wins, including `--adapters grok` or
`--adapters none`. A project install still defaults to `grok`.

Harness rules and the harness overlay stay on the project install. A user
install writes the core rules (`data-handling`, `secrets`) and does not
write `AGENTS-SYMKIT.md`, `~/.claude/CLAUDE.md`, or `~/.codex/AGENTS.md`.
A project still holds one harness. Installing a second harness there
prints a warning.

## What is written

| Path under `$HOME` | Who reads it |
|---|---|
| `.agents/skills/`, `.agents/agents/`, `.agents/rules/` | Core rules plus the installed skills and agents. Codex user skills live in `~/.agents/skills`. |
| `.grok/skills/`, `.grok/agents/`, `.grok/rules/` | Grok (`$GROK_HOME`, default `~/.grok`). Rules apply to every project, so only the core rules are copied. |
| `.claude/skills/`, `.claude/agents/`, `.claude/rules/` | Claude Code. Grok also scans `~/.claude/rules/` when Claude compatibility is on. |
| `.codex/skills/` | Same skills mirror a project install writes. |
| `.codex/agents/` | Native Codex custom agents converted from `.agents/agents/*.md` to TOML. Personal TOML files stay. |
| `.kiro/skills/`, `.kiro/agents/` | Kiro (`$KIRO_HOME`, default `~/.kiro`). Agent files gain `resources` and leave `tools` unset. |
| `.kiro/steering/symkit/` | Core rules. Other files in `~/.kiro/steering/` stay. |
| `.symkit/state.yaml` | One record per harness: role, adapters, and the names that record manages. |

`~/AGENTS.md`, `~/AGENTS-SYMKIT.md`, and `~/.gitignore` are not written.
Package `docs/` are not copied into `~/docs`. Harness truth-rules
(`match-repo`, `aims-as-truth`, course rules) are not copied here.

A skill you already had under `~/.grok/skills/` stays, even when its
folder name matches a library skill, unless an earlier user install
recorded that name and this run no longer includes it.

If `GROK_HOME`, `CODEX_HOME`, or `KIRO_HOME` points somewhere other than
`~/.grok`, `~/.codex`, or `~/.kiro` under this home, symkit warns and still
writes the default dot-directories. It does not follow those variables.

## What is refused

- `symkit init --user`
- `--user` together with a target directory
- `--scaffold`, `--docs`, `--docs-root`, `--migration-docs` (project trees)
- `--user` when `HOME` is unset (`USERPROFILE` on Windows)
- Installing when the home directory is the symkit repo

## Prune

A project install removes role leftovers and library skills the role did
not select. `--user` removes names recorded for the harness you are
installing when this run no longer includes them. Names recorded for a
different harness stay. A shared skill such as `check-citations` stays
while any installed harness still records it. `--no-prune` skips that step.

Re-install merges. The same skill or agent name is overwritten. The
preview names paths that already exist and were not in the previous
managed set.

An older home state that recorded one harness is read as that one record.
The next `--user` install of a different harness keeps it. Harness rules
recorded by that older install are removed, because those rules now belong
on the project.

Open a new Grok, Claude, Codex, or Kiro session after install.

## Skills only

```bash
symkit export --user --skills all --yes
symkit export --user --skills write-tests,pre-merge-check --yes
symkit import --user --skills my-skill --yes
```

`export` copies those library skills into `$HOME` and leaves agents and
harness rules alone. `import` copies a skill from `$HOME` back into
`core/library/skills/`. Neither command installs a harness into a project.
See [install.md](install.md#user-skills).

## Uninstall

```bash
symkit uninstall --user --harness research --yes
symkit uninstall --user --yes
```

`--harness` removes that harness's agents and skills and leaves the others.
The command with no `--harness` removes every home install symkit recorded.
A skill symkit did not record is left in place, including under
`~/.kiro/skills/`. Specs and steering files outside `steering/symkit/` stay.
A name still recorded by a harness you kept is not deleted.
