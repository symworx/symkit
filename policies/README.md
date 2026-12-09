# Sandbox policies

Shared presets for Docker Sandboxes. They sit outside every harness and
outside every kit. A class, a lab, and a staff sandbox pick the same
files by name.

These files are not kits. `sbx create --kit` installs skills and tools.
It does not take a policy file, and a policy does not need a path under
`~/.symkit/sbx/kits/`.

These files are a checklist. Docker does not load them. An organization
admin transcribes the choice into Docker Home or the Governance API:
which surface is closed, and which hosts, paths, and servers the tmp
overlay names. One applied policy covers the sandboxes in that team.
symkit does not call `sbx`.

## Pick one file per surface

| Surface | Off | On | Local changes |
|:--------|:----|:---|:--------------|
| Network | `network/network-false.yml` | `network/network-true.yml` | `network/network.tmp.yml` |
| Filesystem | `filesystem/filesystem-false.yml` | `filesystem/filesystem-true.yml` | `filesystem/filesystem.tmp.yml` |
| MCP | `mcp/mcp-false.cedar` | `mcp/mcp-true.cedar` | `mcp/mcp.tmp.cedar` |

`catalog.yaml` names the combinations. `symkit policies` prints them.
`symkit policies coursework` prints one. Learner and instructor are the
two audiences. The instructor row also covers a TA.

| Use case | Network | Filesystem | MCP | Local overlay |
|:---------|:--------|:-----------|:----|:--------------|
| `exam` | `network-false` | `filesystem-false` | `mcp-false` | none |
| `coursework` | `network-true` | `filesystem-true` | `mcp-false` | network, filesystem |
| `coursework-mcp` | `network-true` | `filesystem-true` | `mcp-true` | network, filesystem, mcp |

Both audiences use the same presets in each use case. A wider staff
mount is a path in `filesystem.tmp.yml`, not another preset. An exam
is closed for both. A grading mount would be a new use case in the
catalog.

## What the booleans mean

`false` allows nothing on that surface. Leave that file as it is.

`true` is the empty pattern. Leave that file as it is too. The
commented examples in a `true` file show the shape. They are not a
destination list.

Write this course's hosts, paths, and servers in the `*.tmp.yml` or
`*.tmp.cedar` file next to the preset. Those files are gitignored.
Copy the `true` preset to the tmp name when the tmp file is not there
yet. The tmp file's `id` is `network-local`, `filesystem-local`, or
the Cedar comment says it is the local overlay, so it is not applied
as the shared preset.

`network: true` does not allow every destination. Add a host in
`network.tmp.yml` only when this course uses it, including the model
API. A workload kit's allow list does not grant access while an
organization policy is enforced.

`filesystem: true` does not allow `~/**`. Add the lab path in
`filesystem.tmp.yml` only. A filesystem rule decides whether a host
path may be mounted. It does not apply inside the mount. Put answer
keys outside the allowed path.

`mcp: true` does not open the gateway. Add a `permit` in
`mcp.tmp.cedar` only for a server this course names, matched by
registered name and `identityURL`. Do not add
`permit (principal, action, resource)`.

`approval` stays `false`. Approval is the person at the keyboard, not
an instructor gate. Deny wins over allow.
