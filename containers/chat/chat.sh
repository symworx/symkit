#!/bin/sh
# Copyright (c) 2026, Nathaniel T. Berry
# Licensed under the Apache License, Version 2.0.
#
# One persona per process. The system prompt is the mounted file.
# Weights stay in the Ollama data volume. This process does not publish
# the API port and does not write a transcript.

set -eu

MODEL="${OLLAMA_MODEL:-nemotron-3.5-bolt:e2b}"
PROMPT="${PROMPT_FILE:-/prompt.md}"

if [ ! -f "$PROMPT" ]; then
  echo "symkit-chat: mount a system prompt at ${PROMPT}" >&2
  exit 1
fi

if grep -q '"""' "$PROMPT"; then
  echo "symkit-chat: prompt contains \"\"\" and cannot be loaded as a Modelfile SYSTEM" >&2
  exit 1
fi

ollama serve >/tmp/ollama-serve.log 2>&1 &
server=$!
cleanup() {
  kill "$server" 2>/dev/null || true
  wait "$server" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

i=0
while ! ollama list >/dev/null 2>&1; do
  i=$((i + 1))
  if [ "$i" -gt 90 ]; then
    echo "symkit-chat: ollama did not become ready" >&2
    cat /tmp/ollama-serve.log >&2
    exit 1
  fi
  sleep 1
done

if ! ollama show "$MODEL" >/dev/null 2>&1; then
  echo "symkit-chat: pulling ${MODEL}" >&2
  ollama pull "$MODEL"
fi

if [ -n "${VISIT_NOTE:-}" ]; then
  note=$VISIT_NOTE
else
  note="Today is $(date +'%A, %B %-d, %Y')."
fi

{
  printf 'FROM %s\n' "$MODEL"
  printf 'PARAMETER num_ctx 8192\n'
  printf 'SYSTEM """\n'
  cat "$PROMPT"
  printf '\n%s Use this date. Do not invent a different day.\n' "$note"
  printf '"""\n'
} >/tmp/Modelfile

ollama create symkit-persona -f /tmp/Modelfile >/dev/null
echo "symkit-chat: ${MODEL}. Thinking is off. Ctrl-D ends the visit." >&2
if [ -n "${CONNECT_BANNER:-}" ]; then
  printf '\n%s\n\n' "$CONNECT_BANNER"
fi
ollama run symkit-persona --think=false --hidethinking
