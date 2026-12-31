# Local persona chat

A try-out so you can talk to one `characters` or `household` role on your own machine. It is not a production deployment. There is no auth, no TLS, no published API, and no saved transcript. The default model is small and will drop the rules in the prompt. Stay in the room with a child. For a hosted chat, export the same role and paste `system-prompt.md` into Bedrock. symkit still does not deploy.

One command exports that role, builds the image if it is not already cached, and opens a terminal chat. The image does not contain model weights. The first run downloads them into a `symkit-ollama` volume and later runs reuse the volume.

## Install

From a checkout of this repo:

1. Install [Podman](https://podman.io/) or Docker. The script uses Podman when both are present.
2. Install a stable Rust toolchain (`cargo`). `./cli/symkit` builds `target/debug/symkit` the first time the chat script exports a role.
3. Leave disk space for the Ollama image and for `nemotron-3.5-bolt:e2b`. Each is a few gigabytes. The first start also needs a network so the container can pull the model. Keep the `:e2b` tag. The tag with no size is the much larger Bolt model.

You do not install Ollama on the host. It runs inside the container.

## Run

From the repo root, in a terminal:

```bash
./containers/chat/run characters santa
```

The script writes that role's prompt to a temp directory, mounts only `system-prompt.md`, and starts a container named `symkit-chat`. Type the way you would talk to the character. A parent line in the message wins over the bit. Ctrl-D ends the visit and removes the container. The model volume stays.

Only one chat can run at a time. If a previous run is still around, remove it and start again:

```bash
podman rm -f symkit-chat
```

Use `docker rm -f symkit-chat` when the script picked Docker.

### Roles

| Command | Who |
|:--------|:----|
| `./containers/chat/run characters santa` | Santa |
| `./containers/chat/run characters head-elf` | Head elf |
| `./containers/chat/run characters norad-command-center` | Story lookout for the public tracker page |
| `./containers/chat/run characters easter-bunny` | Easter Bunny |
| `./containers/chat/run characters tooth-fairy` | Tooth fairy |
| `./containers/chat/run household storyteller` | Bedtime storyteller |
| `./containers/chat/run household au-pair` | Au pair |
| `./containers/chat/run household mr-fix-it` | Mr. Fix-It |

`materials` on either harness is the limits with no character.

### Another model

The Containerfile pins `ollama/ollama:0.40.24` and defaults the model to `nemotron-3.5-bolt:e2b`. Set a different Ollama tag for one visit:

```bash
OLLAMA_MODEL=qwen3.5:4b ./containers/chat/run characters santa
```

A larger tag is still this same local demo. It is pulled into `symkit-ollama` the first time you ask for it.

## What a start does

1. `./cli/symkit export` writes one Bedrock prompt for that harness and role. Peers are not in the file.
2. `podman build` or `docker build` tags the image `symkit-chat`. A cached build is quick. Weights are not copied in.
3. The container starts Ollama on `127.0.0.1:11434` inside the container. That port is not published on the host.
4. The first start pulls the model. Later starts reuse `symkit-ollama`.
5. The prompt becomes the system text for a model named `symkit-persona`, with today's date taken from the host clock. Santa, the head elf, and the tracker window use Mountain Time, and they hear how many days until or since Christmas Day. The NORAD Santa Tracker is open from 4 a.m. Mountain Time on December 24 until 3 a.m. Mountain Time on December 25. Outside that window the note says the tracker is closed. There is no date tool. Before the chat, Santa prints `... CONNECTING TO THE NORTH POLE ...` while Christmas is still ahead. While the tracker is live he does not take the visit: the run prints `... SANTA IS BUSY ...` and stops. After 3 a.m. Mountain Time on December 25 he stays unavailable through the end of the year: the run prints `... THE JOURNEY IS OVER ...` and stops. The head elf prints `... CONNECTING TO THE WORKSHOP ...`. The story lookout prints `... THE TRACKER PAGE IS UP ...` and opens only while the public page is up. Otherwise it prints `... CONNECTION CLOSED ...` and stops. It says it is not NORAD. `ollama run` takes the terminal with thinking turned off, so the reasoning trace is not printed.

The skill file `check-citations` is part of a normal export and is not mounted here. This chat has no tools.
