# Export

`symkit export` writes reviewable artifacts for Amazon Bedrock AgentCore and
Microsoft Foundry. It does not deploy, commit, or choose a model.

```bash
symkit export ~/out --to bedrock --harness education --role instructor
symkit export ~/out --to foundry --harness education --pack learner
symkit export ~/out --to all --harness engineering
symkit export ~/out --to all --all --dry-run
```

Pass `--yes` when stdin is not a TTY. `--dry-run` prints the plan and writes
nothing.

## What you can export

| Flags | Artifacts |
|:------|:----------|
| `--harness H` | Every role of that harness, one artifact each |
| `--harness H --role R` | That role |
| `--harness H --pack P` | That pack, repeatable. Core rules and always-on skills are included. Role skills are not |
| `--all` | Every active role, one artifact each |

`--all` does not merge roles into one agent, and it does not take `--harness`,
`--role`, or `--pack`. Staff and learner stay separate files. It is not the
default.

`--to bedrock` and `--to foundry` can be repeated, or combined as
`--to bedrock,foundry`. `--to all` means both targets.

A harness alias such as `teaching` exports under the canonical harness id
(`education`).

## Layout

```text
<dest>/index.md
<dest>/bedrock/<harness>/<role>/
<dest>/bedrock/<harness>/packs/<pack>/
<dest>/foundry/<harness>/<role>/
<dest>/foundry/<harness>/packs/<pack>/
```

Packs sit under `packs/` so a pack id that matches a role id does not collide.
This command replaces the artifact directories it writes. Other directories
stay. `index.md` lists this run.

Each directory has `EXPORT_NOTES.md`.

### Bedrock

AgentCore harness config, not a classic Bedrock Agent.

- `harness.yaml` uses CreateHarness field names: `harnessName` and `skills[].path`.
- `system-prompt.md` is the prompt. Pass that file as the system prompt text when you deploy.
- Skill paths are `skills/<name>`, relative to the artifact directory.

`harnessName` is letters, digits, and underscores, at most 40 characters.
Hyphens in catalog ids become underscores. The file omits the model and the
execution role. CreateHarness requires an execution role ARN; set that
yourself. An omitted model uses a service default that can change.

### Foundry

A prompt agent definition, `kind: prompt`, in `agent.yaml`.

Use it as a direct AgentDefinition:

```bash
azd ai agent add <service> --file agent.yaml
```

It is not an AgentManifest wrapper, not a hosted container, and not a
workflow. Model and tools are omitted. The prompt schema has no skills field.
Skill folders beside `agent.yaml` are inputs for `azd ai skill`.

## What the prompt contains

The prompt is the same text an install would assemble for that selection:

1. The last pack `AGENTS.md`
2. Core rules, then each pack's rules (a later pack replaces the same name)
3. Each pack's agents, with the same replace rule

Names in the role `prune` list are left out. Skill bodies stay files. They
are not pasted into the prompt. `may_spawn` agents stay as markdown in the
prompt. They are not a second harness and not a Foundry workflow.

Workspace stubs, pack docs, and vendor trees are not copied.

## Privilege

A role export is that role's packs only. A learner artifact does not contain
instructor packs. Private packs print a warning. The command still writes
them. Do not publish staff artifacts to a student-facing tree.

The destination cannot be this repository or a path inside it.
