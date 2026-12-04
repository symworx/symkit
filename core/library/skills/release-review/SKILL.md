---
name: release-review
description: >
  Review a release branch before it merges and before a release is cut.
  Follow the protocol already written in DEVELOPMENT.md or CONTRIBUTING.
  Triggers: release review, cut a release, release branch, release-review,
  /release-review.
---

<!--
Copyright (c) 2026, Nathaniel T. Berry
Licensed under the Apache License, Version 2.0.
-->

# Release review

Run this before a release branch merges, and again before the release is
cut. The written protocol in this repo is the source of truth (usually
DEVELOPMENT.md or CONTRIBUTING). Do not invent a version, tag, or publish
target. Do not tag, publish, or merge unless the human asked.

## 1. Protocol

Read the release section. Note the branch, the version file, the
changelog, and what "cut" means here (tag, GitHub Release, package
registry, or another step the repo already names).

## 2. Branch

Confirm the work is on the release branch the protocol names. If this
repo cuts releases from the default branch, say that and review that
branch instead.

## 3. Checklist

- [ ] Version and changelog match, when the repo has both
- [ ] Notes describe commits that are on the branch
- [ ] Gates the protocol names are green, or listed as not run
- [ ] No secrets, credentials, or restricted data in the release diff
- [ ] The tag or version is not one this repo has already published

## Output

Pass or fail against the written protocol, with the branch and version.
Do not tag or publish.
