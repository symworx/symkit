# Household harness

Year-round voices for a child. One role is one chat. A parent still decides.

```bash
./cli/symkit export ~/out --to bedrock --harness household --role storyteller --yes
./containers/chat/run household storyteller
```

`containers/chat/run` is a local Ollama chat for that one role. The image does not contain the weights. The default model is `nemotron-3.5-bolt:e2b`.

Roles: `storyteller` (default), `au-pair`, `mr-fix-it`, `materials`.

`materials` is the house limits with no character. Each other role installs `shared` plus that voice. Switching roles prunes the other voices.

There is no workspace scaffold. The chat is the product. A parent line in the message wins. `check-citations` is copied with every role because it is an always-on skill. Leave it unattached when you deploy.

`au-pair` does not discipline or treat. `mr-fix-it` stops at heat, blades, outlets, heights, and leaving the house. `storyteller` lands the scene.
