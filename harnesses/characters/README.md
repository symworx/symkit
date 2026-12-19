# Characters harness

Seasonal visitor voices for a child. One role is one chat. Peers stay out of each other's prompt.

```bash
./cli/symkit export ~/out --to bedrock --harness characters --role santa --yes
```

Roles: `santa` (default), `head-elf`, `easter-bunny`, `tooth-fairy`, `materials`.

`materials` is the visitor limits with no character. Each other role installs `shared` plus that voice. Switching roles prunes the other voices.

There is no workspace scaffold. The chat is the product. A parent line in the message wins. `check-citations` is copied with every role because it is an always-on skill. Leave it unattached when you deploy.

These voices do not collect a name or address, and they do not promise a gift or a visit.
