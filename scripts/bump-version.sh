#!/usr/bin/env bash
# Copyright (c) 2026, Nathaniel T. Berry
# Licensed under the Apache License, Version 2.0.
#
# Bump the symkit crate version.
#
# Source of truth: root Cargo.toml  [package] version
# This is a single crate (not a workspace). No Python / R pins.
#
# Updates (only these sites):
#   1. [package] version in Cargo.toml
#   2. Cargo.lock entry for name = "symkit"
#   3. version and date-released in CITATION.cff
#   4. Optional CHANGELOG.md stub (--changelog)
#
# Usage:
#   ./scripts/bump-version.sh              # print current version + check
#   ./scripts/bump-version.sh patch        # 0.1.0 → 0.1.1
#   ./scripts/bump-version.sh minor        # 0.1.0 → 0.2.0
#   ./scripts/bump-version.sh major        # 0.1.0 → 1.0.0
#   ./scripts/bump-version.sh set 0.2.0
#   ./scripts/bump-version.sh set 0.2.0-rc.1
#   ./scripts/bump-version.sh set 0.1.0 --yes   # downgrade (not if already on crates.io)
#   ./scripts/bump-version.sh patch --dry-run
#   ./scripts/bump-version.sh minor --changelog
#
# Safe workflow:
#   1. On worx (or an optional release/vX.Y.Z freeze branch):
#        ./scripts/bump-version.sh patch --dry-run
#        ./scripts/bump-version.sh patch --changelog
#   2. Fill in CHANGELOG.md
#   3. git diff, commit, open PR → worx
#   4. After merge: git tag -a vX.Y.Z && git push origin vX.Y.Z
#      (Release workflow publishes crates.io + GitHub Release)
#
# See DEVELOPMENT.md § Releasing.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DRY_RUN=0
DO_CHANGELOG=0
ASSUME_YES=0
ACTION=""
EXPLICIT=""

usage() {
  sed -n '4,33p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -h|--help) usage 0 ;;
    --dry-run) DRY_RUN=1; shift ;;
    --changelog) DO_CHANGELOG=1; shift ;;
    -y|--yes) ASSUME_YES=1; shift ;;
    show|current|check)
      ACTION="show"; shift ;;
    sync)
      ACTION="sync"; shift ;;
    patch|minor|major)
      ACTION="$1"; shift ;;
    set)
      ACTION="set"
      shift
      EXPLICIT="${1:-}"
      if [[ -z "$EXPLICIT" ]]; then
        echo "error: set requires a version, e.g. set 0.2.0" >&2
        exit 1
      fi
      shift
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage 1
      ;;
  esac
done

ACTION="${ACTION:-show}"

read_package_version() {
  awk '
    $0 ~ /^\[package\]/ { in_pkg=1; next }
    in_pkg && $0 ~ /^\[/ { in_pkg=0 }
    in_pkg && $0 ~ /^version/ {
      if (match($0, /"[^"]+"/)) {
        print substr($0, RSTART+1, RLENGTH-2)
        exit
      }
    }
  ' Cargo.toml
}

read_lock_version() {
  awk '
    $0 ~ /^name = "symkit"$/ { hit=1; next }
    hit && $0 ~ /^version = "/ {
      if (match($0, /"[^"]+"/)) {
        print substr($0, RSTART+1, RLENGTH-2)
        exit
      }
    }
    hit && $0 ~ /^\[\[/ { exit }
  ' Cargo.lock
}

read_citation_field() {
  local key="$1"
  [[ -f CITATION.cff ]] || return 0
  awk -v key="$key" '
    $0 ~ "^" key ":[[:space:]]" {
      if (match($0, /"[^"]+"/)) {
        print substr($0, RSTART+1, RLENGTH-2)
        exit
      }
    }
  ' CITATION.cff
}

read_citation_version() {
  read_citation_field version
}

read_citation_date() {
  read_citation_field date-released
}

changelog_release_date() {
  local ver="$1"
  [[ -f CHANGELOG.md ]] || return 0
  awk -v ver="$ver" '
    index($0, "## [" ver "] - ") == 1 {
      if (match($0, /[0-9]{4}-[0-9]{2}-[0-9]{2}/)) {
        print substr($0, RSTART, RLENGTH)
        exit
      }
    }
  ' CHANGELOG.md
}

# Changelog heading date when that section exists; otherwise today.
citation_release_date() {
  local from_log
  from_log="$(changelog_release_date "$1")"
  if [[ -n "$from_log" ]]; then
    printf '%s\n' "$from_log"
  else
    date +%Y-%m-%d
  fi
}

is_valid_version() {
  [[ "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]
}

base_version() {
  local v="$1"
  v="${v%%-*}"
  v="${v%%+*}"
  echo "$v"
}

bump_semver() {
  local kind="$1" current="$2"
  local base major minor patch
  base="$(base_version "$current")"
  IFS=. read -r major minor patch <<<"$base"
  case "$kind" in
    major) echo "$((major + 1)).0.0" ;;
    minor) echo "${major}.$((minor + 1)).0" ;;
    patch) echo "${major}.${minor}.$((patch + 1))" ;;
    *) echo "error: bad bump kind: $kind" >&2; exit 1 ;;
  esac
}

cmp_base_versions() {
  local a b
  a="$(base_version "$1")"
  b="$(base_version "$2")"
  local am an ap bm bn bp
  IFS=. read -r am an ap <<<"$a"
  IFS=. read -r bm bn bp <<<"$b"
  if (( am < bm )); then echo -1; return; fi
  if (( am > bm )); then echo 1; return; fi
  if (( an < bn )); then echo -1; return; fi
  if (( an > bn )); then echo 1; return; fi
  if (( ap < bp )); then echo -1; return; fi
  if (( ap > bp )); then echo 1; return; fi
  echo 0
}

confirm_or_abort() {
  local prompt="$1"
  if [[ "$ASSUME_YES" -eq 1 || "$DRY_RUN" -eq 1 ]]; then
    return 0
  fi
  if [[ ! -t 0 ]]; then
    echo "error: non-interactive shell; re-run with --yes to confirm" >&2
    exit 1
  fi
  local reply
  read -r -p "${prompt} [y/N] " reply
  case "$reply" in
    y|Y|yes|YES) return 0 ;;
    *) echo "Aborted."; exit 1 ;;
  esac
}

report_versions() {
  local expected="$1"
  local ok=1
  local lock cite cite_date log_date

  echo "Package version: ${expected}"
  echo
  echo "  site                          version       status"
  echo "  ----------------------------  ------------  ----------------"
  printf "  %-28s  %-12s  %-16s\n" "Cargo.toml [package]" "$expected" "ok"

  if [[ -f Cargo.lock ]]; then
    lock="$(read_lock_version)"
    if [[ "$lock" == "$expected" ]]; then
      printf "  %-28s  %-12s  %-16s\n" "Cargo.lock (symkit)" "$lock" "ok"
    else
      printf "  %-28s  %-12s  %-16s\n" "Cargo.lock (symkit)" "${lock:--}" "want ${expected}"
      ok=0
    fi
  else
    printf "  %-28s  %-12s  %-16s\n" "Cargo.lock (symkit)" "-" "missing"
    ok=0
  fi

  if [[ -f CITATION.cff ]]; then
    cite="$(read_citation_version)"
    cite_date="$(read_citation_date)"
    if [[ "$cite" == "$expected" ]]; then
      printf "  %-28s  %-12s  %-16s\n" "CITATION.cff version" "$cite" "ok"
    else
      printf "  %-28s  %-12s  %-16s\n" "CITATION.cff version" "${cite:--}" "want ${expected}"
      ok=0
    fi
    log_date="$(changelog_release_date "$expected")"
    if [[ -z "$cite_date" ]]; then
      printf "  %-28s  %-12s  %-16s\n" "CITATION.cff date-released" "-" "missing"
      ok=0
    elif [[ -n "$log_date" && "$cite_date" != "$log_date" ]]; then
      printf "  %-28s  %-12s  %-16s\n" "CITATION.cff date-released" "$cite_date" "want ${log_date}"
      ok=0
    else
      printf "  %-28s  %-12s  %-16s\n" "CITATION.cff date-released" "$cite_date" "ok"
    fi
  else
    printf "  %-28s  %-12s  %-16s\n" "CITATION.cff version" "-" "missing"
    ok=0
  fi

  echo
  if [[ -f CHANGELOG.md ]]; then
    if grep -Eq "^## \[${expected}\]" CHANGELOG.md; then
      echo "CHANGELOG.md: has ## [${expected}] section"
    else
      echo "CHANGELOG.md: no ## [${expected}] section yet (use --changelog for a stub)"
    fi
  else
    echo "CHANGELOG.md: missing"
  fi

  return $((1 - ok))
}

print_change_plan() {
  local old="$1" new="$2"
  local lock cite cite_date new_date
  echo "Plan → ${new}"
  echo
  echo "  site                          old           new"
  echo "  ----------------------------  ------------  ----------------"
  if [[ "$old" != "$new" ]]; then
    printf "  %-28s  %-12s  %-16s\n" "Cargo.toml [package]" "$old" "$new"
  else
    printf "  %-28s  %-12s  %-16s\n" "Cargo.toml [package]" "$old" "(unchanged)"
  fi
  if [[ -f Cargo.lock ]]; then
    lock="$(read_lock_version)"
    printf "  %-28s  %-12s  %-16s\n" "Cargo.lock (symkit)" "${lock:--}" "$new"
  fi
  if [[ -f CITATION.cff ]]; then
    cite="$(read_citation_version)"
    cite_date="$(read_citation_date)"
    new_date="$(citation_release_date "$new")"
    printf "  %-28s  %-12s  %-16s\n" "CITATION.cff version" "${cite:--}" "$new"
    printf "  %-28s  %-12s  %-16s\n" "CITATION.cff date-released" "${cite_date:--}" "$new_date"
  else
    printf "  %-28s  %-12s  %-16s\n" "CITATION.cff version" "-" "missing"
  fi
  echo
}

bump_cargo_toml() {
  local new="$1"
  local tmp
  tmp="$(mktemp)"
  awk -v new="$new" '
    BEGIN { sec = "" }
    /^\[package\]/ { sec = "pkg"; print; next }
    /^\[/ { sec = ""; print; next }
    sec == "pkg" && /^version[[:space:]]*=/ {
      if (match($0, /"[^"]+"/)) {
        print substr($0, 1, RSTART) new substr($0, RSTART + RLENGTH - 1)
        next
      }
    }
    { print }
  ' Cargo.toml >"$tmp"
  mv "$tmp" Cargo.toml
}

bump_cargo_lock() {
  local new="$1"
  [[ -f Cargo.lock ]] || return 0
  local tmp
  tmp="$(mktemp)"
  awk -v new="$new" '
    $0 ~ /^name = "symkit"$/ { hit=1; print; next }
    hit && $0 ~ /^version = "/ {
      if (match($0, /"[^"]+"/)) {
        print substr($0, 1, RSTART) new substr($0, RSTART + RLENGTH - 1)
        hit=0
        next
      }
    }
    hit && $0 ~ /^\[\[/ { hit=0 }
    { print }
  ' Cargo.lock >"$tmp"
  mv "$tmp" Cargo.lock
}

bump_citation() {
  local new="$1" released="$2"
  if [[ ! -f CITATION.cff ]]; then
    echo "warning: CITATION.cff missing; skip" >&2
    return 0
  fi
  local tmp
  tmp="$(mktemp)"
  awk -v new="$new" -v released="$released" '
    BEGIN { saw_date = 0 }
    /^version:[[:space:]]/ {
      if (match($0, /"[^"]+"/)) {
        print substr($0, 1, RSTART) new substr($0, RSTART + RLENGTH - 1)
      } else {
        print "version: \"" new "\""
      }
      next
    }
    /^date-released:[[:space:]]/ {
      saw_date = 1
      if (match($0, /"[^"]+"/)) {
        print substr($0, 1, RSTART) released substr($0, RSTART + RLENGTH - 1)
      } else {
        print "date-released: \"" released "\""
      }
      next
    }
    { print }
    END {
      if (!saw_date) {
        print "date-released: \"" released "\""
      }
    }
  ' CITATION.cff >"$tmp"
  mv "$tmp" CITATION.cff
}

maybe_stub_changelog() {
  local new="$1"
  if [[ ! -f CHANGELOG.md ]]; then
    echo "warning: CHANGELOG.md missing; skip stub" >&2
    return 0
  fi
  if grep -Eq "^## \[${new}\]" CHANGELOG.md; then
    echo "CHANGELOG.md already has ## [${new}]"
    return 0
  fi
  local date
  date="$(date +%Y-%m-%d)"
  local stub
  stub=$(cat <<EOF
## [${new}] - ${date}

### Added

- 

### Changed

- 

### Notes

- 

EOF
)
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "--- dry-run: would prepend CHANGELOG stub for [${new}] ---"
    echo "$stub"
    return 0
  fi
  local tmp
  tmp="$(mktemp)"
  awk -v stub="$stub" -v ver="$new" '
    BEGIN { inserted = 0 }
    /^## \[/ && !inserted {
      print stub
      inserted = 1
    }
    { print }
    END {
      if (!inserted) {
        print ""
        print stub
      }
    }
  ' CHANGELOG.md >"$tmp"
  if grep -Eq '^\[0\.1\.0\]:' "$tmp" && ! grep -Eq "^\[${new}\]:" "$tmp"; then
    awk -v ver="$new" '
      /^## Version Links/ { print; next }
      /^\[0\.1\.0\]:/ && !done {
        print "[" ver "]: https://github.com/symworx/symkit/releases/tag/v" ver
        done=1
      }
      { print }
    ' "$tmp" >"${tmp}.2"
    mv "${tmp}.2" "$tmp"
  fi
  mv "$tmp" CHANGELOG.md
  echo "CHANGELOG.md: added stub section ## [${new}] - ${date}"
  echo "  → edit the bullets, then keep the heading."
}

CURRENT="$(read_package_version)"
if [[ -z "$CURRENT" ]]; then
  echo "error: could not read [package] version from Cargo.toml" >&2
  exit 1
fi

if ! is_valid_version "$CURRENT"; then
  echo "error: current package version looks invalid: '${CURRENT}'" >&2
  exit 1
fi

if [[ "$ACTION" == "show" ]]; then
  echo "Current package version: ${CURRENT}"
  echo
  if report_versions "$CURRENT"; then
    echo
    echo "Cargo.toml, Cargo.lock, and CITATION.cff match."
    exit 0
  else
    echo
    echo "Some sites are out of sync (./scripts/bump-version.sh sync)."
    exit 1
  fi
fi

case "$ACTION" in
  patch|minor|major)
    NEW="$(bump_semver "$ACTION" "$CURRENT")"
    ;;
  sync)
    NEW="$CURRENT"
    ;;
  set)
    NEW="$EXPLICIT"
    if ! is_valid_version "$NEW"; then
      echo "error: invalid version '${NEW}' (want X.Y.Z or X.Y.Z-prerelease)" >&2
      exit 1
    fi
    ;;
  *)
    echo "error: unhandled action: $ACTION" >&2
    exit 1
    ;;
esac

DIRECTION="bump"
if [[ "$NEW" == "$CURRENT" ]]; then
  DIRECTION="sync"
elif [[ "$(cmp_base_versions "$NEW" "$CURRENT")" -lt 0 ]]; then
  DIRECTION="downgrade"
elif [[ "$(cmp_base_versions "$NEW" "$CURRENT")" -eq 0 && "$NEW" != "$CURRENT" ]]; then
  DIRECTION="adjust"
fi

if [[ "$DIRECTION" == "sync" ]]; then
  if report_versions "$CURRENT" >/dev/null 2>&1 && [[ "$DO_CHANGELOG" -eq 0 ]]; then
    echo "Already at ${CURRENT}; Cargo.toml, Cargo.lock, and CITATION.cff match. Nothing to do."
    report_versions "$CURRENT" || true
    exit 0
  fi
  echo "Re-syncing lockfile, citation, and changelog to ${CURRENT}."
  echo
else
  case "$DIRECTION" in
    bump)      echo "Bump:      ${CURRENT} → ${NEW}" ;;
    downgrade) echo "Downgrade: ${CURRENT} → ${NEW}" ;;
    adjust)    echo "Adjust:    ${CURRENT} → ${NEW}" ;;
  esac
fi

[[ "$DRY_RUN" -eq 1 ]] && echo "(dry-run: no files will be written)"
echo

print_change_plan "$CURRENT" "$NEW"

if [[ "$DIRECTION" == "downgrade" ]]; then
  cat <<EOF
Note: this only rewrites package metadata in the working tree.
  • Does not delete git tags, CHANGELOG history, or remote releases.
  • Safe if ${CURRENT} was never published / tagged remotely.
  • If ${CURRENT} is already on crates.io, bump forward instead.

EOF
  confirm_or_abort "Proceed with downgrade to ${NEW}?"
fi

if [[ "$DO_CHANGELOG" -eq 1 && "$DIRECTION" != "downgrade" ]]; then
  maybe_stub_changelog "$NEW"
elif [[ "$DO_CHANGELOG" -eq 1 && "$DIRECTION" == "downgrade" ]]; then
  echo "Skipping --changelog on downgrade."
fi

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "Dry-run complete. Re-run without --dry-run to apply."
  exit 0
fi

bump_cargo_toml "$NEW"
bump_cargo_lock "$NEW"
bump_citation "$NEW" "$(citation_release_date "$NEW")"

echo "Updated. Consistency check:"
echo
if report_versions "$NEW"; then
  echo
  echo "Cargo.toml, Cargo.lock, and CITATION.cff match ${NEW}."
else
  echo
  echo "warning: some sites still disagree; inspect with git diff" >&2
fi

echo
echo "Next steps:"
echo "  1. Review:  git diff"
if [[ "$DIRECTION" == "downgrade" ]]; then
  echo "  2. If you tagged ${CURRENT} locally:  git tag -d v${CURRENT}"
  echo "  3. Commit the corrected version"
elif [[ "$DIRECTION" == "sync" ]]; then
  echo "  2. Commit if the lockfile drift was unintentional"
else
  if [[ "$DO_CHANGELOG" -eq 0 ]]; then
    echo "  2. Ensure CHANGELOG.md has:  ## [${NEW}]"
    echo "     (or re-run with --changelog for a stub)"
  else
    echo "  2. Fill in CHANGELOG.md bullets under ## [${NEW}]"
  fi
  echo "  3. Commit on release/v${NEW} (or develop before the cut)"
  echo "  4. After merge to main:  git tag -a v${NEW} -m v${NEW} && git push origin v${NEW}"
  echo "     (Release workflow publishes crates.io + GitHub Release)"
fi
echo
echo "Accidentally too high?  ./scripts/bump-version.sh set <lower> [--yes]"
