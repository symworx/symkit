---
name: pre-merge-check
description: >
  Run before merging a feature branch into the repo's default branch
  (main, or the default named in DEVELOPMENT.md or CONTRIBUTING).
  Triggers: pre-merge, merge to main, merge to default, ready to merge,
  pre-merge-check, /pre-merge-check.
---

<!--
Copyright (c) 2026, Nathaniel T. Berry
Licensed under the Apache License, Version 2.0.
-->

# Pre-merge check

Run this before a feature branch merges into the default branch. The
branch model in this repo (DEVELOPMENT.md or CONTRIBUTING) names that
branch. Do not merge, push, or tag.

## 1. Branches

- Source: the feature branch (`feat/…`, `fix/…`, or the branch in the PR).
- Destination: the default branch this repo documents. If it does not
  name one, use the remote HEAD (`origin/HEAD`), then local `main`.

## 2. Diff

Review the diff of the source branch against the destination. Stay
inside that diff.

## 3. Gates this repo already names

Run the checks DEVELOPMENT.md, CONTRIBUTING, or CI already list (tests,
format, lint, smoke). Do not add a second runner. If a check cannot be
run, say which one and why.

## 4. Checklist

- [ ] The diff matches the request and stays in scope
- [ ] Tests cover the change, or the reason there are none is written down
- [ ] Docs match if commands, flags, or behavior changed
- [ ] No secrets, credentials, `.env`, or restricted data
- [ ] No second stack, lockfile, or framework this repo does not already use

## Output

Pass or fail for each item, source → destination, and the commands run
with their results. Do not merge.
