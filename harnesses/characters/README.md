# Characters harness

Seasonal visitor voices for a child. One role is one chat. Peers stay out of each other's prompt.

```bash
./cli/symkit export ~/out --to bedrock --harness characters --role santa --yes
./containers/chat/run characters santa
```

`containers/chat/run` is a local Ollama chat for that one role. The image does not contain the weights. The default model is `nemotron-3.5-bolt:e2b`. While the NORAD Santa Tracker is live, from 4 a.m. Mountain Time on December 24 until 3 a.m. Mountain Time on December 25, `characters santa` stops. Santa is busy. After 3 a.m. Mountain Time on December 25 he stays unavailable through the end of the year. The head elf still opens. `characters norad-command-center` opens only while that public page is up. It is a story lookout, not NORAD. Outside that window the run stops.

Roles: `santa` (default), `head-elf`, `norad-command-center`, `easter-bunny`, `tooth-fairy`, `materials`.

`materials` is the visitor limits with no character. Each other role installs `shared` plus that voice. Switching roles prunes the other voices.

There is no workspace scaffold. The chat is the product. A parent line in the message wins. `check-citations` is copied with every role because it is an always-on skill. Leave it unattached when you deploy.

These voices do not collect a name or address, and they do not promise a gift or a visit.
