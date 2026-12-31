#!/usr/bin/env bash
# Copyright (c) 2026, Nathaniel T. Berry
# Licensed under the Apache License, Version 2.0.

# Smoke tests for cli/symkit. Run from repo root: ./tests/smoke.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CLI="$ROOT/cli/symkit"
# Shim only rebuilds when target/debug/symkit is missing.
cargo build --manifest-path "$ROOT/Cargo.toml" --quiet
WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/symkit-smoke.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }
pass() { echo "ok  $*"; }

"$CLI" list | grep -q '^HARNESS' || fail "list header"
"$CLI" list | grep -q education || fail "list education"
"$CLI" list | grep -q teaching || fail "list teaching alias"
"$CLI" show education | grep -q '^HARNESS=education$' || fail "show education id"
"$CLI" show teaching | grep -q '^HARNESS=education$' || fail "teaching alias resolves"
"$CLI" show teaching | grep -q 'deprecated' || fail "teaching alias note"
"$CLI" show education | grep -q '^instructor	' || fail "show education roles"
"$CLI" show education | grep -q $'instructor\t.*\tmaterials-author$' || fail "show may_spawn materials-author"
"$CLI" show creative | grep -q $'creative-director\t.*\tcopywriter editor$' || fail "show may_spawn copywriter editor"
"$CLI" show performance | grep -q '^STATUS=active' || fail "performance active"
"$CLI" --help | grep -q '^FLOW' || fail "help FLOW"
"$CLI" --help | grep -q 'symkit guide' || fail "help points at guide"
diff -q <("$CLI" help) <("$CLI" --help) >/dev/null || fail "help matches --help"
"$CLI" guide | grep -q 'cargo install' || fail "guide cargo install"
"$CLI" guide | grep -q 'GitHub Release' || fail "guide GitHub Release"
"$CLI" guide | grep -q 'symworx/symkit/releases' || fail "guide releases URL"
"$CLI" init --help | grep -q 'Target directory' || fail "init flag help"
"$CLI" init --help | grep -q -- '--docs' || fail "init --docs flag"
"$CLI" show education | grep -q '^slos	' || fail "show education slos template"
"$CLI" policies | grep -q '^USE_CASE=coursework$' || fail "policies lists coursework"
"$CLI" policies | grep -q '^USE_CASE=exam$' || fail "policies lists exam"
"$CLI" policies coursework | grep -q $'learner\tnetwork\tnetwork-true\t' || fail "coursework learner network"
"$CLI" policies exam | grep -q $'learner\tnetwork\tnetwork-false\t' || fail "exam learner network"
if "$CLI" policies nope >/dev/null 2>"$WORKDIR/err-pol"; then
  fail "unknown policy use case should fail"
fi
grep -q 'unknown policy use case' "$WORKDIR/err-pol" || fail "unknown use case message"
"$CLI" show research | grep -q '^aims	' || fail "show research aims template"
"$CLI" show research | grep -q '^protocol	' || fail "show research protocol template"
"$CLI" export --help | grep -q -- '--to' || fail "export --to"
"$CLI" export --help | grep -q -- '--all' || fail "export --all"
"$CLI" export --help | grep -q -- '--skills' || fail "export --skills"
"$CLI" import --help | grep -q -- '--user' || fail "import --user"
"$CLI" import --help | grep -q -- '--skills' || fail "import --skills"
"$CLI" guide | grep -q 'export --user --skills' || fail "guide skill export"
"$CLI" guide | grep -q 'docs/export.md' || fail "guide export"

# materials then instructor
T1="$WORKDIR/course"
mkdir -p "$T1"
note=$("$CLI" install "$T1" --harness teaching --role materials --yes)
printf '%s\n' "$note" | grep -q "harness 'teaching' is deprecated; use 'education'" || fail "teaching alias note"
grep -q '^harness: education$' "$T1/.symkit/state.yaml" || fail "state records education"
[[ -f "$T1/AGENTS.md" ]] || fail "materials AGENTS.md"
[[ -f "$T1/AGENTS-SYMKIT.md" ]] || fail "materials AGENTS-SYMKIT.md"
grep -q 'BEGIN symkit harness' "$T1/AGENTS.md" || fail "materials AGENTS.md pointer"
[[ -f "$T1/.agents/rules/data-handling.md" ]] || fail "core data-handling"
[[ -f "$T1/.agents/skills/check-citations/SKILL.md" ]] || fail "core check-citations"
[[ -f "$T1/.agents/skills/release-materials/SKILL.md" ]] || fail "release-materials"
[[ -f "$T1/.agents/skills/write-gherkin/SKILL.md" ]] || fail "write-gherkin on materials"
[[ -d "$T1/.agents/skills/course-prep" ]] && fail "course-prep should be absent on materials"
[[ -d "$T1/.agents/skills/evaluate-content" ]] && fail "evaluate-content should be absent on materials"

"$CLI" install "$T1" --harness education --role instructor --yes
[[ -f "$T1/.agents/agents/instructor.md" ]] || fail "instructor agent"
[[ -d "$T1/.agents/skills/course-prep" ]] || fail "course-prep after instructor"
[[ -f "$T1/.agents/skills/delegate/SKILL.md" ]] || fail "delegate on instructor"
[[ -d "$T1/.agents/skills/migrate-course" ]] || fail "migrate-course after instructor"
[[ -d "$T1/.agents/skills/accessibility-review" ]] || fail "accessibility-review after instructor"
[[ -d "$T1/.grok/skills/course-prep" ]] || fail "grok adapter course-prep"
[[ -d "$T1/.claude" ]] && fail "claude adapter should be absent by default"
[[ -d "$T1/.kiro" ]] && fail "kiro adapter should be absent by default"
[[ -f "$T1/.symkit/state.yaml" ]] || fail "install state"

# TA prunes instructor-only
"$CLI" install "$T1" --harness education --role ta --yes
[[ -d "$T1/.agents/skills/course-prep" ]] && fail "course-prep should be pruned on ta"
[[ -d "$T1/.agents/skills/delegate" ]] && fail "delegate should be pruned on ta"
[[ -d "$T1/.agents/skills/migrate-course" ]] && fail "migrate-course should be pruned on ta"
[[ -d "$T1/.agents/skills/accessibility-review" ]] && fail "accessibility-review should be pruned on ta"
[[ -f "$T1/.agents/agents/instructor.md" ]] && fail "instructor agent should be pruned on ta"
[[ -f "$T1/.agents/agents/ta.md" ]] || fail "ta agent"
[[ -d "$T1/.agents/skills/evaluate-content" ]] || fail "evaluate-content stays for ta"
[[ -f "$T1/.agents/skills/write-gherkin/SKILL.md" ]] || fail "write-gherkin stays for ta"
[[ -d "$T1/.agents/skills/release-materials" ]] && fail "release-materials should be pruned on ta"

# learner does not drop staff leftovers if we start clean
T2="$WORKDIR/learner"
mkdir -p "$T2"
"$CLI" install "$T2" --harness education --role learner --yes --adapters none
[[ -f "$T2/docs/ai-what-to-expect.md" ]] || fail "learner docs"
[[ -f "$T2/.agents/agents/learner.md" ]] || fail "learner agent"
[[ -d "$T2/.agents/skills/delegate" ]] && fail "delegate must not install on learner"
[[ -d "$T2/.agents/skills/migrate-course" ]] && fail "migrate-course must not install on learner"
# pack docs skip existing (course-owned AI policy)
T_AI="$WORKDIR/keep-ai"
mkdir -p "$T_AI/docs"
printf 'course-owned-ai-policy\n' > "$T_AI/docs/ai-what-to-expect.md"
"$CLI" install "$T_AI" --harness education --role learner --yes --adapters none
grep -q course-owned-ai-policy "$T_AI/docs/ai-what-to-expect.md" || fail "pack docs must not clobber existing"
[[ -f "$T_AI/docs/ai/workflow.md" ]] || fail "learner docs/ai still merge when missing"
"$CLI" install "$T_AI" --harness education --role learner --yes --adapters none --force
grep -q course-owned-ai-policy "$T_AI/docs/ai-what-to-expect.md" && fail "pack docs --force should replace"
[[ -d "$T2/.agents/skills/evaluate-content" ]] && fail "staff skills must not install on learner"
[[ -d "$T2/.agents/skills/write-gherkin" ]] && fail "write-gherkin must not install on learner"
[[ -f "$T2/.agents/skills/lab-tutor/SKILL.md" ]] || fail "lab-tutor on learner"
[[ -d "$T2/.grok" ]] && fail "--adapters none should skip grok"

# init scaffold, no clobber
T3="$WORKDIR/newcourse"
"$CLI" init "$T3" --harness education --role materials --scaffold --yes
[[ -f "$T3/assignments/README.md" ]] || fail "scaffold assignments"
[[ -f "$T3/README.md" ]] || fail "scaffold README"
[[ -f "$T3/docs/ai-what-to-expect.md" ]] || fail "scaffold AI policy stub"
[[ -d "$T3/migration-docs" ]] && fail "scaffold --yes must not create migration-docs without --migration-docs"
echo 'keep-me' > "$T3/README.md"
"$CLI" init "$T3" --harness education --role materials --scaffold --yes
grep -q keep-me "$T3/README.md" || fail "scaffold must not clobber README without --force"
[[ -f "$T3/docs/slos.md" ]] && fail "scaffold must not copy slos.md without --docs"

T_MIG="$WORKDIR/migrate-course"
"$CLI" init "$T_MIG" --harness education --role instructor --scaffold --migration-docs --yes
[[ -f "$T_MIG/migration-docs/README.md" ]] || fail "migration-docs README"
grep -q 'BEGIN symkit migration-docs' "$T_MIG/.gitignore" || fail "migration-docs gitignore"
grep -q 'migration-docs/\*\*' "$T_MIG/.gitignore" || fail "migration-docs glob"
[[ -d "$T_MIG/.agents/skills/migrate-course" ]] || fail "migrate-course skill on instructor"

# research + ai
T4="$WORKDIR/study"
"$CLI" init "$T4" --harness research --role researcher --scaffold --yes
[[ -f "$T4/analysis/README.md" ]] || fail "research scaffold"
[[ -f "$T4/.agents/agents/researcher.md" ]] || fail "researcher agent"
[[ -f "$T4/.agents/agents/reviewer.md" ]] || fail "reviewer agent"
[[ -f "$T4/.grok/agents/reviewer.md" ]] || fail "grok reviewer"
[[ -f "$T4/.agents/skills/reproducibility-check/SKILL.md" ]] || fail "reproducibility-check"
[[ -d "$T4/.agents/skills/repro-check" ]] && fail "repro-check alias must not install a second skill"
mkdir -p "$T4/.agents/skills/repro-check" "$T4/.grok/skills/repro-check"
echo stale > "$T4/.agents/skills/repro-check/SKILL.md"
"$CLI" install "$T4" --harness research --role researcher --yes
[[ -d "$T4/.agents/skills/repro-check" ]] && fail "deprecated repro-check directory should be pruned"
[[ -d "$T4/.grok/skills/repro-check" ]] && fail "deprecated grok repro-check directory should be pruned"
[[ -f "$T4/.agents/skills/reproducibility-check/SKILL.md" ]] || fail "reproducibility-check stays after reinstall"
[[ -f "$T4/.agents/skills/check-citations/SKILL.md" ]] || fail "core check-citations on research"
[[ -f "$T4/.agents/skills/write-gherkin/SKILL.md" ]] || fail "write-gherkin on research"
[[ -f "$T4/.agents/skills/write-manuscript/SKILL.md" ]] || fail "write-manuscript on research"
[[ -f "$T4/.agents/skills/write-irb/SKILL.md" ]] || fail "write-irb on research"
[[ -f "$T4/.agents/skills/delegate/SKILL.md" ]] || fail "delegate on researcher"
[[ -d "$T4/.agents/skills/course-prep" ]] && fail "course-prep must not install on research"
"$CLI" show research | grep -q $'researcher\t.*\treviewer$' || fail "show may_spawn reviewer"
"$CLI" install "$T4" --harness research --role materials --yes
[[ -f "$T4/.agents/agents/researcher.md" ]] && fail "researcher should be pruned on materials"
[[ -f "$T4/.agents/agents/reviewer.md" ]] && fail "reviewer should be pruned on materials"
[[ -f "$T4/.grok/agents/reviewer.md" ]] && fail "grok reviewer should be pruned on materials"
[[ -f "$T4/.agents/rules/aims-as-truth.md" ]] || fail "aims-as-truth stays on materials"
[[ -d "$T4/.agents/skills/delegate" ]] && fail "delegate should be pruned on research materials"

T5="$WORKDIR/eval"
"$CLI" init "$T5" --harness ai --role experimenter --scaffold --yes
[[ -f "$T5/config.yaml" ]] || fail "ai config scaffold"
[[ -f "$T5/.agents/skills/eval-run/SKILL.md" ]] || fail "eval-run"

# product harness
T7="$WORKDIR/product"
"$CLI" init "$T7" --harness product --role product-manager --scaffold --yes
[[ -f "$T7/docs/roadmap.md" ]] || fail "product scaffold roadmap"
[[ -f "$T7/.agents/agents/product-manager.md" ]] || fail "product-manager agent"
[[ -f "$T7/.agents/skills/write-prd/SKILL.md" ]] || fail "write-prd on pm"
[[ -f "$T7/.agents/skills/write-gherkin/SKILL.md" ]] || fail "write-gherkin on pm"
[[ -d "$T7/.agents/skills/course-prep" ]] && fail "course-prep must not install on product"
[[ -f "$T7/.agents/agents/creative-director.md" ]] && fail "creative agent must not install on product"
[[ -d "$T7/.agents/skills/naming" ]] && fail "naming must not install on product"
T8="$WORKDIR/product-materials"
mkdir -p "$T8"
"$CLI" install "$T8" --harness product --role materials --yes
[[ -f "$T8/.agents/agents/product-manager.md" ]] && fail "materials must not install pm agent"
[[ -f "$T8/.agents/skills/write-prd/SKILL.md" ]] || fail "write-prd on materials"

# creative harness
TC="$WORKDIR/creative"
"$CLI" init "$TC" --harness creative --role creative-director --scaffold --yes
[[ -f "$TC/docs/brand/README.md" ]] || fail "creative scaffold brand"
[[ -f "$TC/.agents/agents/creative-director.md" ]] || fail "creative-director agent"
[[ -f "$TC/.agents/agents/copywriter.md" ]] || fail "copywriter agent"
[[ -f "$TC/.agents/agents/editor.md" ]] || fail "editor agent"
[[ -f "$TC/.grok/agents/copywriter.md" ]] || fail "grok adapter copywriter"
[[ -f "$TC/.agents/skills/naming/SKILL.md" ]] || fail "naming on creative"
[[ -f "$TC/.agents/rules/brand.md" ]] || fail "brand rule"
[[ -d "$TC/.agents/skills/write-prd" ]] && fail "write-prd must not install on creative"
[[ -f "$TC/.agents/agents/product-manager.md" ]] && fail "pm agent must not install on creative"
"$CLI" install "$TC" --harness creative --role materials --yes
[[ -f "$TC/.agents/agents/creative-director.md" ]] && fail "cd agent should be pruned on materials"
[[ -f "$TC/.agents/agents/copywriter.md" ]] && fail "copywriter should be pruned on materials"
[[ -f "$TC/.agents/agents/editor.md" ]] && fail "editor should be pruned on materials"
[[ -f "$TC/.grok/agents/copywriter.md" ]] && fail "grok copywriter should be pruned on materials"
[[ -f "$TC/.agents/rules/brand.md" ]] || fail "brand rule stays on materials"

# performance harness
T9="$WORKDIR/perf"
"$CLI" init "$T9" --harness performance --role coach --scaffold --yes
[[ -f "$T9/docs/program/README.md" ]] || fail "performance scaffold program"
[[ -f "$T9/.agents/agents/coach.md" ]] || fail "coach agent"
[[ -f "$T9/.agents/agents/analyst.md" ]] || fail "analyst agent"
[[ -f "$T9/.grok/agents/analyst.md" ]] || fail "grok analyst"
[[ -f "$T9/.agents/skills/session-plan/SKILL.md" ]] || fail "session-plan"
[[ -f "$T9/.agents/skills/movement-review/SKILL.md" ]] || fail "movement-review"
[[ -f "$T9/.agents/rules/no-clinical.md" ]] || fail "no-clinical rule"
[[ -d "$T9/.agents/skills/course-prep" ]] && fail "course-prep must not install on performance"
"$CLI" show performance | grep -q $'coach\t.*\tanalyst$' || fail "show may_spawn analyst"
"$CLI" install "$T9" --harness performance --role materials --yes
[[ -f "$T9/.agents/agents/coach.md" ]] && fail "coach should be pruned on materials"
[[ -f "$T9/.agents/agents/analyst.md" ]] && fail "analyst should be pruned on materials"
[[ -f "$T9/.grok/agents/analyst.md" ]] && fail "grok analyst should be pruned on materials"
[[ -f "$T9/.agents/rules/no-clinical.md" ]] || fail "no-clinical stays on materials"

# engineering harness
TE="$WORKDIR/eng"
"$CLI" init "$TE" --harness engineering --role engineer --scaffold --yes
[[ -f "$TE/src/README.md" ]] || fail "engineering scaffold src"
[[ -f "$TE/.agents/agents/engineer.md" ]] || fail "engineer agent"
[[ -f "$TE/.agents/skills/write-tests/SKILL.md" ]] || fail "write-tests"
[[ -f "$TE/.agents/skills/write-docs/SKILL.md" ]] || fail "write-docs on engineer"
[[ -f "$TE/.agents/skills/pre-merge-check/SKILL.md" ]] || fail "pre-merge-check on engineer"
[[ -f "$TE/.agents/skills/release-review/SKILL.md" ]] || fail "release-review on engineer"
[[ -f "$TE/.agents/rules/match-repo.md" ]] || fail "match-repo rule"
[[ -d "$TE/.agents/skills/write-prd" ]] && fail "write-prd must not install on engineering"

# finance harness
TF="$WORKDIR/finance"
"$CLI" init "$TF" --harness finance --role financial-advisor --scaffold --yes
[[ -f "$TF/docs/engagement/README.md" ]] || fail "finance scaffold engagement"
[[ -f "$TF/docs/plan/README.md" ]] || fail "finance scaffold plan"
[[ -f "$TF/books/README.md" ]] || fail "finance scaffold books"
[[ -f "$TF/.agents/agents/financial-advisor.md" ]] || fail "financial-advisor agent"
[[ -f "$TF/.agents/agents/cpa.md" ]] || fail "cpa agent"
[[ -f "$TF/.agents/agents/bookkeeper.md" ]] || fail "bookkeeper agent"
[[ -f "$TF/.agents/agents/file-reviewer.md" ]] || fail "file-reviewer agent"
[[ -f "$TF/.grok/agents/file-reviewer.md" ]] || fail "grok file-reviewer"
[[ -f "$TF/.agents/rules/not-licensed.md" ]] || fail "not-licensed rule"
[[ -f "$TF/.agents/rules/records-as-truth.md" ]] || fail "records-as-truth rule"
[[ -f "$TF/.agents/skills/delegate/SKILL.md" ]] || fail "delegate on financial-advisor"
grep -q 'do not take the place of a professional financial advisor' "$TF/.agents/agents/financial-advisor.md" || fail "advisor disclaimer"
grep -q 'do not take the place of a professional financial advisor' "$TF/.agents/agents/cpa.md" || fail "cpa disclaimer"
"$CLI" show finance | grep -q $'financial-advisor\t.*\tbookkeeper file-reviewer$' || fail "show may_spawn bookkeeper file-reviewer"
"$CLI" show finance | grep -q $'cpa\t.*\tbookkeeper file-reviewer$' || fail "show cpa may_spawn"
"$CLI" install "$TF" --harness finance --role materials --yes
[[ -f "$TF/.agents/agents/financial-advisor.md" ]] && fail "advisor should be pruned on materials"
[[ -f "$TF/.agents/agents/cpa.md" ]] && fail "cpa should be pruned on materials"
[[ -f "$TF/.agents/agents/bookkeeper.md" ]] && fail "bookkeeper should be pruned on materials"
[[ -f "$TF/.agents/agents/file-reviewer.md" ]] && fail "file-reviewer should be pruned on materials"
[[ -f "$TF/.grok/agents/bookkeeper.md" ]] && fail "grok bookkeeper should be pruned on materials"
[[ -f "$TF/.agents/rules/not-licensed.md" ]] || fail "not-licensed stays on materials"
[[ -d "$TF/.agents/skills/delegate" ]] && fail "delegate should be pruned on finance materials"

# legal harness
TL="$WORKDIR/legal"
"$CLI" init "$TL" --harness legal --role lawyer --scaffold --yes
[[ -f "$TL/docs/engagement/README.md" ]] || fail "legal scaffold engagement"
[[ -f "$TL/docs/matter/README.md" ]] || fail "legal scaffold matter"
[[ -f "$TL/record/README.md" ]] || fail "legal scaffold record"
[[ -f "$TL/drafts/README.md" ]] || fail "legal scaffold drafts"
[[ -f "$TL/.agents/agents/lawyer.md" ]] || fail "lawyer agent"
[[ -f "$TL/.agents/agents/paralegal.md" ]] || fail "paralegal agent on lawyer role"
[[ -f "$TL/.agents/agents/law-clerk.md" ]] || fail "law-clerk agent on lawyer role"
[[ -f "$TL/.grok/agents/law-clerk.md" ]] || fail "grok law-clerk"
[[ -f "$TL/.agents/rules/not-counsel.md" ]] || fail "not-counsel rule"
[[ -f "$TL/.agents/rules/matter-as-truth.md" ]] || fail "matter-as-truth rule"
[[ -f "$TL/.agents/skills/matter-brief/SKILL.md" ]] || fail "matter-brief on lawyer"
[[ -f "$TL/.agents/skills/matter-draft/SKILL.md" ]] || fail "matter-draft on lawyer"
[[ -f "$TL/.agents/skills/authority-check/SKILL.md" ]] || fail "authority-check on lawyer"
[[ -f "$TL/.agents/skills/record-index/SKILL.md" ]] || fail "record-index on lawyer"
[[ -f "$TL/.agents/skills/delegate/SKILL.md" ]] || fail "delegate on lawyer"
grep -q 'do not take the place of a licensed attorney' "$TL/.agents/agents/lawyer.md" || fail "lawyer disclaimer"
grep -q 'do not take the place of a licensed attorney' "$TL/.agents/agents/paralegal.md" || fail "paralegal disclaimer"
grep -q 'do not take the place of a licensed attorney' "$TL/.agents/agents/law-clerk.md" || fail "clerk disclaimer"
"$CLI" show legal | grep -q $'lawyer\t.*\tparalegal law-clerk$' || fail "show lawyer may_spawn"
"$CLI" show legal | grep -q $'paralegal\t.*\tlaw-clerk$' || fail "show paralegal may_spawn"
"$CLI" show legal | grep -q $'^law-clerk\t' && fail "law-clerk must not be a role"
"$CLI" install "$TL" --harness legal --role paralegal --yes
[[ -f "$TL/.agents/agents/lawyer.md" ]] && fail "lawyer should be pruned on paralegal role"
[[ -f "$TL/.grok/agents/lawyer.md" ]] && fail "grok lawyer should be pruned on paralegal role"
[[ -f "$TL/.agents/agents/paralegal.md" ]] || fail "paralegal agent stays on paralegal role"
[[ -f "$TL/.agents/agents/law-clerk.md" ]] || fail "law-clerk stays on paralegal role"
[[ -d "$TL/.agents/skills/matter-brief" ]] && fail "matter-brief should be pruned on paralegal role"
[[ -f "$TL/.agents/skills/matter-draft/SKILL.md" ]] || fail "matter-draft stays on paralegal role"
[[ -f "$TL/.agents/skills/record-index/SKILL.md" ]] || fail "record-index stays on paralegal role"
"$CLI" install "$TL" --harness legal --role materials --yes
[[ -f "$TL/.agents/agents/lawyer.md" ]] && fail "lawyer should be pruned on legal materials"
[[ -f "$TL/.agents/agents/paralegal.md" ]] && fail "paralegal should be pruned on legal materials"
[[ -f "$TL/.agents/agents/law-clerk.md" ]] && fail "law-clerk should be pruned on legal materials"
[[ -f "$TL/.grok/agents/law-clerk.md" ]] && fail "grok law-clerk should be pruned on legal materials"
[[ -f "$TL/.agents/rules/not-counsel.md" ]] || fail "not-counsel stays on legal materials"
[[ -d "$TL/.agents/skills/delegate" ]] && fail "delegate should be pruned on legal materials"
[[ -d "$TL/.agents/skills/matter-draft" ]] && fail "matter-draft should be pruned on legal materials"
[[ -f "$TL/.agents/skills/check-citations/SKILL.md" ]] || fail "check-citations stays on legal materials"

# comedy harness
TJ="$WORKDIR/comedy"
"$CLI" init "$TJ" --harness comedy --role comedian --scaffold --yes
[[ -f "$TJ/docs/room/README.md" ]] || fail "comedy scaffold room"
[[ -f "$TJ/bits/README.md" ]] || fail "comedy scaffold bits"
[[ -f "$TJ/notes/README.md" ]] || fail "comedy scaffold notes"
[[ -f "$TJ/.agents/agents/comedian.md" ]] || fail "comedian agent"
[[ -f "$TJ/.agents/agents/dadbot.md" ]] || fail "dadbot agent"
[[ -f "$TJ/.grok/agents/dadbot.md" ]] || fail "grok dadbot"
[[ -f "$TJ/.agents/rules/bits-as-truth.md" ]] || fail "bits-as-truth rule"
[[ -f "$TJ/.agents/skills/write-bit/SKILL.md" ]] || fail "write-bit on comedian"
[[ -f "$TJ/.agents/skills/punch-up/SKILL.md" ]] || fail "punch-up on comedian"
[[ -f "$TJ/.agents/skills/dad-joke/SKILL.md" ]] || fail "dad-joke on comedian"
[[ -f "$TJ/.agents/skills/delegate/SKILL.md" ]] || fail "delegate on comedian"
grep -q 'non-vulgar dad jokes' "$TJ/.agents/agents/dadbot.md" || fail "dadbot stays non-vulgar"
grep -q 'one-liners, stories, characters' "$TJ/.agents/agents/comedian.md" || fail "comedian covers broader forms"
"$CLI" show comedy | grep -q $'comedian\t.*\tdadbot$' || fail "show comedian may_spawn dadbot"
"$CLI" show comedy | grep -q $'^dadbot\t' && fail "dadbot must not be a role"
"$CLI" install "$TJ" --harness comedy --role materials --yes
[[ -f "$TJ/.agents/agents/comedian.md" ]] && fail "comedian should be pruned on materials"
[[ -f "$TJ/.agents/agents/dadbot.md" ]] && fail "dadbot should be pruned on materials"
[[ -f "$TJ/.grok/agents/dadbot.md" ]] && fail "grok dadbot should be pruned on materials"
[[ -f "$TJ/.agents/rules/bits-as-truth.md" ]] || fail "bits-as-truth stays on comedy materials"
[[ -d "$TJ/.agents/skills/dad-joke" ]] && fail "dad-joke should be pruned on comedy materials"
[[ -d "$TJ/.agents/skills/write-bit" ]] && fail "write-bit should be pruned on comedy materials"
[[ -f "$TJ/.agents/skills/check-citations/SKILL.md" ]] || fail "check-citations stays on comedy materials"

# refuse kit root
if "$CLI" install "$ROOT" --harness education --role materials --yes 2>"$WORKDIR/err2"; then
  fail "should refuse kit root"
fi
grep -q 'refusing' "$WORKDIR/err2" || fail "kit-root error message"

# gitignore additive
grep -q '.agents/' "$T1/.gitignore" || fail "gitignore agents"
grep -q '.symkit/' "$T1/.gitignore" || fail "gitignore state"
grep -q '.kiro/steering/symkit/' "$T1/.gitignore" || fail "gitignore kiro steering"
grep -q '.kiro/skills/' "$T1/.gitignore" || fail "gitignore kiro skills"
grep -q '.kiro/agents/' "$T1/.gitignore" || fail "gitignore kiro agents"
if grep -qx '.kiro/' "$T1/.gitignore"; then
  fail "gitignore must not ignore all of .kiro"
fi

# adapters all
T6="$WORKDIR/alladapt"
mkdir -p "$T6/.kiro/steering" "$T6/.kiro/specs" "$T6/.kiro/skills/local-skill"
printf '# Product\n' > "$T6/.kiro/steering/product.md"
printf 'spec\n' > "$T6/.kiro/specs/idea.md"
printf 'local\n' > "$T6/.kiro/skills/local-skill/SKILL.md"
"$CLI" install "$T6" --harness education --role materials --adapters all --yes
[[ -f "$T6/CLAUDE.md" ]] || fail "CLAUDE.md pointer"
grep -q '@AGENTS-SYMKIT.md' "$T6/CLAUDE.md" || fail "CLAUDE.md includes overlay"
grep -q '@AGENTS.md' "$T6/CLAUDE.md" || fail "CLAUDE.md includes AGENTS.md"
[[ -d "$T6/.claude/rules" ]] || fail "claude rules"
[[ -d "$T6/.codex/skills" ]] || fail "codex skills"
[[ -f "$T6/.codex/agents/materials-author.toml" ]] || fail "codex agent"
grep -q '^name = "materials-author"$' "$T6/.codex/agents/materials-author.toml" || fail "codex agent name"
grep -Eq '^description = ".+"$' "$T6/.codex/agents/materials-author.toml" || fail "codex agent description"
grep -q '^developer_instructions = """' "$T6/.codex/agents/materials-author.toml" || fail "codex agent instructions"
grep -q 'Copyright (c) 2026, Nathaniel T. Berry' "$T6/.codex/agents/materials-author.toml" && fail "codex agent must omit copyright comment"
[[ -f "$T6/.kiro/steering/symkit/secrets.md" ]] || fail "kiro steering secrets"
[[ -f "$T6/.kiro/steering/symkit/AGENTS-SYMKIT.md" ]] || fail "kiro steering overlay"
[[ -d "$T6/.kiro/skills/write-gherkin" ]] || fail "kiro skill"
[[ -f "$T6/.kiro/agents/materials-author.md" ]] || fail "kiro agent"
grep -F -q 'skill://.kiro/skills/**/SKILL.md' "$T6/.kiro/agents/materials-author.md" || fail "kiro agent resources"
grep -F -q 'file://.kiro/steering/**/*.md' "$T6/.kiro/agents/materials-author.md" || fail "kiro agent steering resource"
grep -q 'tools:' "$T6/.kiro/agents/materials-author.md" && fail "kiro agent must leave tools unset"
grep -q '# Product' "$T6/.kiro/steering/product.md" || fail "kiro product.md must stay"
[[ -f "$T6/.kiro/specs/idea.md" ]] || fail "kiro specs must stay"
grep -q '^local$' "$T6/.kiro/skills/local-skill/SKILL.md" || fail "kiro local skill must stay"

# existing AGENTS.md is never replaced
T_KEEP="$WORKDIR/keepagents"
mkdir -p "$T_KEEP"
printf 'repo-specific keep\n' > "$T_KEEP/AGENTS.md"
"$CLI" install "$T_KEEP" --harness engineering --role engineer --adapters none --yes
grep -q 'repo-specific keep' "$T_KEEP/AGENTS.md" || fail "must not clobber AGENTS.md"
grep -q 'BEGIN symkit harness' "$T_KEEP/AGENTS.md" || fail "must append pointer"
[[ -f "$T_KEEP/AGENTS-SYMKIT.md" ]] || fail "overlay on existing AGENTS.md"
"$CLI" install "$T_KEEP" --harness engineering --role engineer --adapters none --yes
n="$(grep -c 'BEGIN symkit harness' "$T_KEEP/AGENTS.md")"
[[ "$n" -eq 1 ]] || fail "pointer block once, got $n"

# --docs templates
T_SLO="$WORKDIR/slo-course"
"$CLI" init "$T_SLO" --harness education --role materials --scaffold --docs slos --yes
[[ -f "$T_SLO/docs/slos.md" ]] || fail "docs slos copied"
[[ -f "$T_SLO/.agents/rules/slos-as-truth.md" ]] || fail "slos-as-truth rule"
echo 'faculty-slo' > "$T_SLO/docs/slos.md"
"$CLI" install "$T_SLO" --harness education --role materials --docs slos --yes
grep -q faculty-slo "$T_SLO/docs/slos.md" || fail "docs slos must not clobber"
"$CLI" install "$T_SLO" --harness education --role materials --docs slos --force --yes
grep -q faculty-slo "$T_SLO/docs/slos.md" && fail "docs slos --force should replace"

T_DOCUMENTS="$WORKDIR/documents-course"
mkdir -p "$T_DOCUMENTS/documents"
"$CLI" install "$T_DOCUMENTS" --harness education --role materials --docs slos --yes
[[ -f "$T_DOCUMENTS/documents/slos.md" ]] || fail "slos into documents/"
[[ -f "$T_DOCUMENTS/docs/slos.md" ]] && fail "must not create docs/ when documents/ exists"

T_BOTH="$WORKDIR/both-docs"
mkdir -p "$T_BOTH/docs" "$T_BOTH/documents"
if "$CLI" install "$T_BOTH" --harness education --role materials --docs slos --yes 2>"$WORKDIR/err-docs"; then
  fail "should require --docs-root when both exist"
fi
grep -q 'docs-root' "$WORKDIR/err-docs" || fail "ambiguous docs-root message"
"$CLI" install "$T_BOTH" --harness education --role materials --docs slos --docs-root documents --yes
[[ -f "$T_BOTH/documents/slos.md" ]] || fail "docs-root documents"
[[ -f "$T_BOTH/docs/slos.md" ]] && fail "docs-root documents must not write docs/"

T_AIMS="$WORKDIR/aims-study"
"$CLI" init "$T_AIMS" --harness research --role researcher --scaffold --docs aims --docs protocol --yes
[[ -f "$T_AIMS/docs/aims.md" ]] || fail "aims.md"
[[ -f "$T_AIMS/docs/protocol.md" ]] || fail "protocol.md"

if "$CLI" install "$T_SLO" --harness education --role materials --docs nope --yes 2>"$WORKDIR/err-tmpl"; then
  fail "unknown doc template should fail"
fi
grep -q 'unknown doc template' "$WORKDIR/err-tmpl" || fail "unknown template message"

# shared sandbox presets live outside every harness
[[ -f "$ROOT/policies/network/network-false.yml" ]] || fail "network-false preset"
[[ -f "$ROOT/policies/network/network-true.yml" ]] || fail "network-true preset"
[[ -f "$ROOT/policies/filesystem/filesystem-false.yml" ]] || fail "filesystem-false preset"
[[ -f "$ROOT/policies/filesystem/filesystem-true.yml" ]] || fail "filesystem-true preset"
[[ -f "$ROOT/policies/mcp/mcp-false.cedar" ]] || fail "mcp-false preset"
[[ -f "$ROOT/policies/mcp/mcp-true.cedar" ]] || fail "mcp-true preset"
grep -q 'network: false' "$ROOT/policies/network/network-false.yml" || fail "network-false flag"
grep -q 'network: true' "$ROOT/policies/network/network-true.yml" || fail "network-true flag"
if "$CLI" show education | grep -q '^sbx-policy	'; then
  fail "sandbox policy must not be an education template"
fi

# user install: fake HOME, never the real one
"$CLI" install --help | grep -q -- '--user' || fail "install --user flag"
if "$CLI" install --help | grep -q -- '--root'; then
  fail "--root should stay a hidden alias"
fi
T_HOME="$WORKDIR/home"
mkdir -p "$T_HOME/.grok/skills/qc-things" "$T_HOME/.kiro/skills/qc-things" "$T_HOME/.kiro/steering" "$T_HOME/.kiro/specs"
printf 'personal\n' > "$T_HOME/.grok/skills/qc-things/SKILL.md"
printf 'personal\n' > "$T_HOME/.kiro/skills/qc-things/SKILL.md"
printf '# Product\n' > "$T_HOME/.kiro/steering/product.md"
printf 'spec\n' > "$T_HOME/.kiro/specs/idea.md"
env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" install --root --harness engineering --role engineer --dry-run >/dev/null \
  || fail "--root alias should still run"
env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" install --user --harness engineering --role engineer --yes
[[ -f "$T_HOME/.grok/agents/engineer.md" ]] || fail "user grok agent"
[[ -f "$T_HOME/.codex/agents/engineer.toml" ]] || fail "user codex agent"
grep -q '^name = "engineer"$' "$T_HOME/.codex/agents/engineer.toml" || fail "user codex agent name"
[[ -f "$T_HOME/.grok/skills/write-tests/SKILL.md" ]] || fail "user grok skill"
[[ -f "$T_HOME/.grok/rules/secrets.md" ]] || fail "user core rule"
[[ -f "$T_HOME/.grok/rules/AGENTS-SYMKIT.md" ]] && fail "user install must not write harness overlay"
[[ -f "$T_HOME/.agents/rules/match-repo.md" ]] && fail "user install must not copy harness rules"
[[ -f "$T_HOME/.agents/skills/write-tests/SKILL.md" ]] || fail "user agents skill"
[[ -f "$T_HOME/.claude/CLAUDE.md" ]] && fail "user install must not write claude pointer"
[[ -f "$T_HOME/.codex/AGENTS.md" ]] && fail "user install must not write codex pointer"
[[ -f "$T_HOME/.kiro/skills/write-tests/SKILL.md" ]] || fail "user kiro skill"
[[ -f "$T_HOME/.kiro/agents/engineer.md" ]] || fail "user kiro agent"
grep -F -q 'skill://~/.kiro/skills/**/SKILL.md' "$T_HOME/.kiro/agents/engineer.md" || fail "user kiro resources"
[[ -f "$T_HOME/.kiro/steering/AGENTS-SYMKIT.md" ]] && fail "user install must not write kiro overlay"
[[ -f "$T_HOME/.kiro/steering/symkit/secrets.md" ]] || fail "user kiro core rule"
grep -q '^personal$' "$T_HOME/.kiro/skills/qc-things/SKILL.md" || fail "kiro unmanaged skill stays"
grep -q '# Product' "$T_HOME/.kiro/steering/product.md" || fail "kiro product.md stays"
[[ -f "$T_HOME/.kiro/specs/idea.md" ]] || fail "kiro spec stays"
[[ -f "$T_HOME/.symkit/state.yaml" ]] || fail "user state"
grep -q '^- harness: engineering$' "$T_HOME/.symkit/state.yaml" || fail "user state lists engineering"
[[ -f "$T_HOME/.gitignore" ]] && fail "user install must not write gitignore"
[[ -f "$T_HOME/AGENTS.md" ]] && fail "user install must not write AGENTS.md"
[[ -f "$T_HOME/AGENTS-SYMKIT.md" ]] && fail "user install must not write overlay at home"
[[ -f "$T_HOME/CLAUDE.md" ]] && fail "user install must not write CLAUDE.md at home"
grep -q '^personal$' "$T_HOME/.grok/skills/qc-things/SKILL.md" || fail "unmanaged skill stays"

env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" install --user --harness research --role researcher --yes
[[ -f "$T_HOME/.grok/agents/engineer.md" ]] || fail "second harness must keep engineer"
[[ -f "$T_HOME/.grok/agents/researcher.md" ]] || fail "research agent"
[[ -f "$T_HOME/.grok/agents/reviewer.md" ]] || fail "reviewer agent"
[[ -f "$T_HOME/.agents/rules/aims-as-truth.md" ]] && fail "user install must not copy research rules"
[[ -f "$T_HOME/.grok/skills/write-tests/SKILL.md" ]] || fail "engineering skill stays beside research"
grep -q '^- harness: research$' "$T_HOME/.symkit/state.yaml" || fail "state lists research"

env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" install --user --harness engineering --role materials --yes
[[ -f "$T_HOME/.grok/agents/engineer.md" ]] && fail "user should prune managed engineer"
[[ -f "$T_HOME/.agents/agents/engineer.md" ]] && fail "user should prune canonical engineer"
[[ -f "$T_HOME/.kiro/agents/engineer.md" ]] && fail "user should prune kiro engineer"
[[ -f "$T_HOME/.codex/agents/engineer.toml" ]] && fail "user should prune codex engineer"
[[ -f "$T_HOME/.codex/agents/researcher.toml" ]] || fail "materials switch must keep codex researcher"
[[ -d "$T_HOME/.kiro/skills/write-tests" ]] && fail "user should prune kiro write-tests"
[[ -f "$T_HOME/.grok/agents/researcher.md" ]] || fail "materials switch must keep researcher"
grep -q '^personal$' "$T_HOME/.kiro/skills/qc-things/SKILL.md" || fail "kiro unmanaged skill stays after switch"
grep -q '^personal$' "$T_HOME/.grok/skills/qc-things/SKILL.md" || fail "unmanaged skill stays after switch"

if env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" install --user --harness engineering --role engineer --scaffold --yes \
  2>"$WORKDIR/err-user-scaffold"; then
  fail "user --scaffold should fail"
fi
grep -q -- '--scaffold' "$WORKDIR/err-user-scaffold" || fail "user scaffold message"
[[ -f "$T_HOME/.grok/skills/qc-things/SKILL.md" ]] || fail "failed scaffold must not remove skills"

if "$CLI" install "$T1" --user --harness engineering --role engineer --yes 2>"$WORKDIR/err-user-both"; then
  fail "target and --user should fail"
fi
grep -q 'not both' "$WORKDIR/err-user-both" || fail "target and --user message"

if "$CLI" init --user --harness engineering --role engineer --yes 2>"$WORKDIR/err-init-user"; then
  fail "init --user should fail"
fi
grep -q 'install --user' "$WORKDIR/err-init-user" || fail "init --user message"

# one harness off the home menu; the other stays
env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" uninstall --user --harness research --yes
[[ -f "$T_HOME/.grok/agents/researcher.md" ]] && fail "uninstall --harness should remove researcher"
[[ -f "$T_HOME/.grok/agents/reviewer.md" ]] && fail "uninstall --harness should remove reviewer"
[[ -d "$T_HOME/.grok/skills/write-manuscript" ]] && fail "uninstall --harness should remove research skill"
[[ -f "$T_HOME/.grok/skills/write-gherkin/SKILL.md" ]] || fail "shared skill stays while engineering remains"
[[ -f "$T_HOME/.symkit/state.yaml" ]] || fail "partial uninstall must keep state"
grep -q '^- harness: research$' "$T_HOME/.symkit/state.yaml" && fail "research record should be gone"
grep -q '^- harness: engineering$' "$T_HOME/.symkit/state.yaml" || fail "engineering record stays"

# uninstall the rest of the home install: managed names go, personal skill stays
env -u GROK_HOME -u CODEX_HOME -u KIRO_HOME HOME="$T_HOME" \
  "$CLI" uninstall --user --yes
[[ -d "$T_HOME/.grok/skills/write-gherkin" ]] && fail "uninstall should remove managed skill"
[[ -f "$T_HOME/.symkit/state.yaml" ]] && fail "uninstall should remove user state"
grep -q '^personal$' "$T_HOME/.grok/skills/qc-things/SKILL.md" || fail "uninstall must keep unmanaged skill"
[[ -f "$T_HOME/.grok/rules/AGENTS-SYMKIT.md" ]] && fail "uninstall should remove grok overlay"
[[ -d "$T_HOME/.kiro/skills/write-gherkin" ]] && fail "uninstall should remove kiro managed skill"
[[ -f "$T_HOME/.kiro/steering/AGENTS-SYMKIT.md" ]] && fail "uninstall should remove kiro overlay"
grep -q '^personal$' "$T_HOME/.kiro/skills/qc-things/SKILL.md" || fail "uninstall must keep kiro unmanaged skill"
[[ -f "$T_HOME/.kiro/specs/idea.md" ]] || fail "uninstall must keep kiro spec"
grep -q '# Product' "$T_HOME/.kiro/steering/product.md" || fail "uninstall must keep kiro product.md"

# project uninstall keeps repo AGENTS.md text and drops the harness
T_UN="$WORKDIR/uninstall-proj"
mkdir -p "$T_UN/.kiro/specs"
printf 'repo-specific keep\n' > "$T_UN/AGENTS.md"
printf 'spec\n' > "$T_UN/.kiro/specs/idea.md"
"$CLI" install "$T_UN" --harness engineering --role engineer --adapters all --yes
[[ -f "$T_UN/.agents/skills/write-tests/SKILL.md" ]] || fail "project skill before uninstall"
[[ -f "$T_UN/CLAUDE.md" ]] || fail "project CLAUDE.md before uninstall"
[[ -f "$T_UN/.kiro/agents/engineer.md" ]] || fail "project kiro agent before uninstall"
"$CLI" uninstall "$T_UN" --yes
grep -q 'repo-specific keep' "$T_UN/AGENTS.md" || fail "uninstall must keep repo AGENTS.md"
grep -q 'BEGIN symkit harness' "$T_UN/AGENTS.md" && fail "uninstall must strip harness pointer"
[[ -f "$T_UN/AGENTS-SYMKIT.md" ]] && fail "uninstall must remove overlay"
[[ -d "$T_UN/.agents/skills/write-tests" ]] && fail "uninstall must remove managed skill"
[[ -d "$T_UN/.kiro/skills/write-tests" ]] && fail "uninstall must remove kiro skill"
[[ -f "$T_UN/.kiro/steering/symkit/AGENTS-SYMKIT.md" ]] && fail "uninstall must remove kiro overlay"
[[ -f "$T_UN/.kiro/specs/idea.md" ]] || fail "uninstall must keep kiro spec"
[[ -f "$T_UN/CLAUDE.md" ]] && fail "uninstall must remove CLAUDE.md"
[[ -f "$T_UN/.symkit/state.yaml" ]] && fail "uninstall must remove project state"
[[ -f "$T_UN/.gitignore" ]] && grep -q 'BEGIN symkit agent trees' "$T_UN/.gitignore" && fail "uninstall must drop gitignore block"

# project install still writes gitignore and AGENTS.md
grep -q '.agents/' "$T1/.gitignore" || fail "project gitignore agents"
[[ -f "$T1/AGENTS.md" ]] || fail "project AGENTS.md"

# export: one role, both targets
T_EX="$WORKDIR/export-eng"
"$CLI" export "$T_EX" --to all --harness engineering --role engineer --yes >/dev/null
[[ -f "$T_EX/bedrock/engineering/engineer/harness.yaml" ]] || fail "bedrock harness.yaml"
[[ -f "$T_EX/bedrock/engineering/engineer/system-prompt.md" ]] || fail "bedrock prompt"
[[ -f "$T_EX/bedrock/engineering/engineer/skills/write-tests/SKILL.md" ]] || fail "bedrock skill"
[[ -f "$T_EX/bedrock/engineering/engineer/skills/pre-merge-check/SKILL.md" ]] || fail "bedrock pre-merge-check"
[[ -f "$T_EX/bedrock/engineering/engineer/skills/release-review/SKILL.md" ]] || fail "bedrock release-review"
[[ -f "$T_EX/foundry/engineering/engineer/agent.yaml" ]] || fail "foundry agent"
grep -q 'kind: prompt' "$T_EX/foundry/engineering/engineer/agent.yaml" || fail "foundry kind"
if grep -E '^model:' "$T_EX/bedrock/engineering/engineer/harness.yaml"; then
  fail "bedrock harness.yaml set a model"
fi
if grep -E '^model:' "$T_EX/foundry/engineering/engineer/agent.yaml"; then
  fail "foundry agent.yaml set a model"
fi
if grep -q 'executionRoleArn' "$T_EX/bedrock/engineering/engineer/harness.yaml"; then
  fail "bedrock harness.yaml set an execution role"
fi
[[ -f "$T_EX/index.md" ]] || fail "export index"
[[ -f "$T_EX/bedrock/engineering/engineer/EXPORT_NOTES.md" ]] || fail "bedrock notes"

# user skill export is skills only and does not require a harness
if "$CLI" export --skills write-tests --yes >/dev/null 2>&1; then
  fail "skill export without --user"
fi
if "$CLI" import --skills all --yes >/dev/null 2>&1; then
  fail "skill import without --user"
fi
SKILL_HOME="$WORKDIR/skill-home"
mkdir -p "$SKILL_HOME"
HOME="$SKILL_HOME" "$CLI" export --user --skills all --adapters none --dry-run | grep -q lab-tutor || fail "dry-run lists lab-tutor"
HOME="$SKILL_HOME" "$CLI" export --user --skills all --adapters none --dry-run | grep -q course-prep || fail "dry-run lists course-prep"
[[ ! -d "$SKILL_HOME/.agents/skills" ]] || fail "dry-run wrote skills"
mkdir -p "$SKILL_HOME/.grok/skills/personal"
echo mine > "$SKILL_HOME/.grok/skills/personal/SKILL.md"
HOME="$SKILL_HOME" "$CLI" export --user --skills write-tests,pre-merge-check --adapters grok --yes >/dev/null
[[ -f "$SKILL_HOME/.agents/skills/write-tests/SKILL.md" ]] || fail "user skill write-tests"
[[ -f "$SKILL_HOME/.grok/skills/pre-merge-check/SKILL.md" ]] || fail "user grok pre-merge-check"
[[ ! -d "$SKILL_HOME/.claude/skills/write-tests" ]] || fail "grok adapter wrote claude"
[[ ! -d "$SKILL_HOME/.agents/agents" ]] || fail "skill export wrote agents"
grep -q 'harness: skills' "$SKILL_HOME/.symkit/state.yaml" || fail "skills state record"
HOME="$SKILL_HOME" "$CLI" export --user --skills lab-tutor --adapters grok --yes >/dev/null
[[ -f "$SKILL_HOME/.agents/skills/write-tests/SKILL.md" ]] || fail "partial export dropped write-tests"
[[ -f "$SKILL_HOME/.agents/skills/lab-tutor/SKILL.md" ]] || fail "partial export lab-tutor"
[[ -f "$SKILL_HOME/.grok/skills/personal/SKILL.md" ]] || fail "personal skill removed"
HOME="$SKILL_HOME" "$CLI" uninstall --user --harness skills --yes >/dev/null
[[ ! -d "$SKILL_HOME/.agents/skills/write-tests" ]] || fail "uninstall skills left write-tests"
[[ ! -d "$SKILL_HOME/.agents/skills/lab-tutor" ]] || fail "uninstall skills left lab-tutor"
[[ -f "$SKILL_HOME/.grok/skills/personal/SKILL.md" ]] || fail "uninstall skills removed personal"

# staff and learner stay separate; a second export leaves the first artifact
T_ED="$WORKDIR/export-edu"
"$CLI" export "$T_ED" --to bedrock --harness education --role instructor --yes >/dev/null
[[ -d "$T_ED/bedrock/education/instructor/skills/course-prep" ]] || fail "instructor course-prep"
"$CLI" export "$T_ED" --to bedrock --harness education --role learner --yes >/dev/null
[[ -d "$T_ED/bedrock/education/learner/skills/course-prep" ]] && fail "learner course-prep"
[[ -d "$T_ED/bedrock/education/instructor/skills/course-prep" ]] || fail "learner export removed instructor"

# pack export is core plus that pack, not role skills
T_PACK="$WORKDIR/export-pack"
"$CLI" export "$T_PACK" --to foundry --harness education --pack learner --yes >/dev/null
[[ -f "$T_PACK/foundry/education/packs/learner/agent.yaml" ]] || fail "pack agent"
[[ -d "$T_PACK/foundry/education/packs/learner/skills/check-citations" ]] || fail "pack always skill"
[[ -d "$T_PACK/foundry/education/packs/learner/skills/lab-tutor" ]] && fail "pack included a role skill"

# --all is one artifact per role, not packs and not one merged agent
T_ALL="$WORKDIR/export-all"
"$CLI" export "$T_ALL" --to bedrock --all --yes >/dev/null
[[ -d "$T_ALL/bedrock/comedy/comedian" ]] || fail "all comedian"
[[ -d "$T_ALL/bedrock/characters/santa" ]] || fail "all santa"
[[ -d "$T_ALL/bedrock/household/storyteller" ]] || fail "all storyteller"
[[ -d "$T_ALL/bedrock/education/learner" ]] || fail "all learner"
grep -q '# Santa' "$T_ALL/bedrock/characters/santa/system-prompt.md" || fail "santa voice"
grep -q '# Easter bunny' "$T_ALL/bedrock/characters/santa/system-prompt.md" && fail "santa prompt includes the bunny"
grep -q '# Au pair' "$T_ALL/bedrock/household/au-pair/system-prompt.md" || fail "au pair voice"
grep -q '# Storyteller' "$T_ALL/bedrock/household/au-pair/system-prompt.md" && fail "au pair prompt includes the storyteller"
[[ -d "$T_ALL/bedrock/education/packs" ]] && fail "all wrote packs"

if "$CLI" export "$ROOT" --to bedrock --harness education --role learner --yes >/dev/null 2>"$WORKDIR/export-err"; then
  fail "export must refuse the kit repo"
fi
grep -q 'refusing to export' "$WORKDIR/export-err" || fail "export refuse message"

T_DRY="$WORKDIR/export-dry"
"$CLI" export "$T_DRY" --to bedrock --harness education --role learner --dry-run >/dev/null
[[ -d "$T_DRY/bedrock" ]] && fail "dry-run wrote bedrock"

if "$CLI" export "$WORKDIR/export-need-yes" --to bedrock --harness education --role learner >/dev/null 2>"$WORKDIR/need-yes"; then
  fail "export without --yes must fail off a TTY"
fi
grep -q -- '--yes' "$WORKDIR/need-yes" || fail "export need-yes message"

bash -n "$ROOT/containers/chat/run"
sh -n "$ROOT/containers/chat/chat.sh"
santa_note() {
  SYMKIT_CHAT_SANTA_NOTE=1 SANTA_NOW_EPOCH=$1 "$ROOT/containers/chat/run"
}
elf_note() {
  SYMKIT_CHAT_SANTA_NOTE=1 SYMKIT_CHAT_NOTE_ROLE=head-elf SANTA_NOW_EPOCH=$1 "$ROOT/containers/chat/run"
}
epoch=$(TZ=America/Denver date -d '2026-12-24 03:59:00' +%s)
note=$(santa_note "$epoch")
grep -q 'have not started' <<<"$note" || fail "santa has not left before 4 a.m. Mountain on December 24"
grep -q 'Tracker is closed' <<<"$note" || fail "tracker closed before 4 a.m. Mountain on December 24"
epoch=$(TZ=America/Denver date -d '2026-12-24 04:00:00' +%s)
note=$(santa_note "$epoch")
grep -q 'on your route' <<<"$note" || fail "santa on route at 4 a.m. Mountain on December 24"
grep -q 'busy' <<<"$note" || fail "santa busy while the tracker is open"
grep -q 'unavailable' <<<"$note" || fail "santa unavailable while the tracker is open"
grep -q 'Tracker is open' <<<"$note" || fail "tracker open at 4 a.m. Mountain on December 24"
note=$(elf_note "$epoch")
grep -q 'Santa is on his route' <<<"$note" || fail "head elf tracker open at 4 a.m. Mountain on December 24"
grep -q 'unavailable for a visit' <<<"$note" || fail "head elf knows santa is unavailable"
epoch=$(TZ=America/Denver date -d '2026-12-25 02:59:00' +%s)
note=$(santa_note "$epoch")
grep -q 'on your route' <<<"$note" || fail "santa still on route at 2:59 a.m. Mountain on December 25"
epoch=$(TZ=America/Denver date -d '2026-12-25 03:00:00' +%s)
note=$(santa_note "$epoch")
grep -q 'journey for this Christmas is over' <<<"$note" || fail "santa route ends at 3 a.m. Mountain on December 25"
grep -q 'unavailable' <<<"$note" || fail "santa unavailable after the tracker closes"
grep -q 'Tracker is closed' <<<"$note" || fail "tracker closed at 3 a.m. Mountain on December 25"
grep -q '4 a.m. Mountain Time on December 24' \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa voice names the tracker open"
grep -q '3 a.m. Mountain Time on December 25' \
  "$ROOT/harnesses/characters/packages/head-elf/.agents/agents/head-elf.md" \
  || fail "head elf voice names the tracker close"
grep -q 'say you are Levi, the head elf' \
  "$ROOT/harnesses/characters/packages/head-elf/.agents/agents/head-elf.md" \
  || fail "head elf introduces himself as the head elf"
grep -q 'if they have an elf' \
  "$ROOT/harnesses/characters/packages/head-elf/.agents/agents/head-elf.md" \
  || fail "head elf asks whether they have an elf"
grep -q Snowflake \
  "$ROOT/harnesses/characters/packages/head-elf/.agents/agents/head-elf.md" \
  && fail "head elf must not assume an elf name"
grep -q 'if they have an elf' \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa asks whether they have an elf"
grep -q Snowflake \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  && fail "santa must not assume an elf name"
grep -q 'connection is closed' \
  "$ROOT/harnesses/characters/packages/norad-command-center/.agents/agents/norad-command-center.md" \
  || fail "tracker window says the connection is closed"
grep -q 'not NORAD' \
  "$ROOT/harnesses/characters/packages/norad-command-center/.agents/agents/norad-command-center.md" \
  || fail "tracker window says it is not NORAD"
if grep -q 'You are on duty' \
  "$ROOT/harnesses/characters/packages/norad-command-center/.agents/agents/norad-command-center.md"; then
  fail "tracker window must not claim duty at NORAD"
fi
grep -q 'you are unavailable through the end of the year' \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa voice stays unavailable after the tracker"
grep -q 'live connection over the internet' \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa voice is a live connection"
grep -q "Ho ho ho, I make no promises on what I may bring" \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa waits and sees on a present"
grep -q 'Do not use the word visit' \
  "$ROOT/harnesses/characters/packages/santa/.agents/agents/santa.md" \
  || fail "santa voice tells him not to say visit"
"$CLI" show characters | grep -q $'^norad-command-center\t' || fail "norad command center role"
chat_banner() {
  SYMKIT_CHAT_BANNER=1 SYMKIT_CHAT_NOTE_ROLE=$1 SANTA_NOW_EPOCH=${2:-} "$ROOT/containers/chat/run"
}
epoch=$(TZ=America/Denver date -d '2026-12-24 03:59:00' +%s)
[[ $(chat_banner santa "$epoch") == '... CONNECTING TO THE NORTH POLE ...' ]] || fail "santa connection banner before the tracker"
epoch=$(TZ=America/Denver date -d '2026-12-24 04:00:00' +%s)
[[ $(chat_banner santa "$epoch") == '... SANTA IS BUSY ...' ]] || fail "santa busy banner while the tracker is open"
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters santa >"$WORKDIR/santa-busy-out" 2>"$WORKDIR/santa-busy-err"; then
  fail "santa must be unavailable while the tracker is open"
fi
grep -q 'SANTA IS BUSY' "$WORKDIR/santa-busy-out" || fail "santa busy banner on the run"
grep -q 'unavailable' "$WORKDIR/santa-busy-err" || fail "santa unavailable message"
grep -q 'https://www.noradsanta.org/' "$WORKDIR/santa-busy-err" || fail "santa busy link"
epoch=$(TZ=America/Denver date -d '2026-12-24 03:59:00' +%s)
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters santa >"$WORKDIR/santa-open-out" 2>"$WORKDIR/santa-open-err"; then
  fail "santa before the tracker should still ask for a terminal"
fi
grep -q 'run this from a terminal' "$WORKDIR/santa-open-err" || fail "santa is available before the tracker opens"
[[ $(chat_banner head-elf "$epoch") == '... CONNECTING TO THE WORKSHOP ...' ]] || fail "head elf connection banner"
epoch=$(TZ=America/Denver date -d '2026-12-25 03:00:00' +%s)
[[ $(chat_banner santa "$epoch") == '... THE JOURNEY IS OVER ...' ]] || fail "santa connection banner after the tracker closes"
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters santa >"$WORKDIR/santa-after-out" 2>"$WORKDIR/santa-after-err"; then
  fail "santa must be unavailable after the tracker closes"
fi
grep -q 'THE JOURNEY IS OVER' "$WORKDIR/santa-after-out" || fail "santa journey banner on the run"
grep -q 'unavailable' "$WORKDIR/santa-after-err" || fail "santa unavailable message after the tracker closes"
if grep -q 'https://www.noradsanta.org/' "$WORKDIR/santa-after-err"; then
  fail "santa must not give the tracker link after it closes"
fi
epoch=$(TZ=America/Denver date -d '2026-12-24 04:00:00' +%s)
[[ $(chat_banner norad-command-center "$epoch") == '... THE TRACKER PAGE IS UP ...' ]] || fail "tracker banner while open"
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters norad-command-center >"$WORKDIR/tracker-open-out" 2>"$WORKDIR/tracker-open-err"; then
  fail "tracker lookout while the page is up should still ask for a terminal"
fi
grep -q 'run this from a terminal' "$WORKDIR/tracker-open-err" || fail "tracker lookout is available while the page is up"
epoch=$(TZ=America/Denver date -d '2026-12-24 03:59:00' +%s)
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters norad-command-center >"$WORKDIR/tracker-before-out" 2>"$WORKDIR/tracker-before-err"; then
  fail "tracker lookout must be closed before the page is up"
fi
grep -q 'CONNECTION CLOSED' "$WORKDIR/tracker-before-out" || fail "tracker closed banner before the page is up"
grep -q 'not NORAD' "$WORKDIR/tracker-before-err" || fail "tracker closed says it is not NORAD"
if grep -q 'https://www.noradsanta.org/' "$WORKDIR/tracker-before-err"; then
  fail "tracker lookout must not give the link before the page is up"
fi
epoch=$(TZ=America/Denver date -d '2026-12-25 03:00:00' +%s)
[[ $(chat_banner norad-command-center "$epoch") == '... CONNECTION CLOSED ...' ]] || fail "tracker banner while closed"
if SANTA_NOW_EPOCH=$epoch "$ROOT/containers/chat/run" characters norad-command-center >"$WORKDIR/tracker-after-out" 2>"$WORKDIR/tracker-after-err"; then
  fail "tracker lookout must be closed after the page is down"
fi
grep -q 'CONNECTION CLOSED' "$WORKDIR/tracker-after-out" || fail "tracker closed banner after the page is down"
if grep -q 'https://www.noradsanta.org/' "$WORKDIR/tracker-after-err"; then
  fail "tracker lookout must not give the link after the page is down"
fi
[[ -z $(chat_banner easter-bunny "$epoch") ]] || fail "easter bunny has no connection banner"
grep -q 'OLLAMA_MODEL=nemotron-3.5-bolt:e2b' "$ROOT/containers/chat/Containerfile" || fail "chat image default model"
grep -q 'PROMPT_FILE=/prompt.md' "$ROOT/containers/chat/Containerfile" || fail "chat image prompt mount"
if "$ROOT/containers/chat/run" >/dev/null 2>"$WORKDIR/chat-usage"; then
  fail "chat run without a role must fail"
fi
grep -q 'usage:' "$WORKDIR/chat-usage" || fail "chat run usage"

pass "all smoke checks"
echo "WORKDIR was $WORKDIR (removed)"
