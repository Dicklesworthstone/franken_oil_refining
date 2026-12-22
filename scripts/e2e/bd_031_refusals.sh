#!/usr/bin/env bash
# BD-031 end to end: the refusal registry, its generated catalogue, the INV-OWN-07 lint and the phase-aware fix-route
# check. No mocks: the real registries/refusals.toml and aliases.toml, the real generator, xtask and test binaries.
#
# Steps (bead BD-031, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); absent -> exit 2
#   2  the registries parse as typed rows (`xtask lint registries` exits 0) and every §60.9 code, EDR key and P1 key is
#      registered with its key, class, exit, owner, raisers and fix (`bd_031 every_section_60_9`); parse(render(rows))
#      = rows for 10^4 generated registries and for the live one (forl-registry `bd_031_roundtrip`)
#   3  `xtask lint refusals` on the workspace exits 0 (INV-OWN-07: every raise site registered for its crate)
#   4  the planted defects fail with the expected rule and location and the honest controls pass: xtask `bd_031`
#      (planted source tree, planted registry rules, stale catalogue, unreadable inputs) and `bd_031_routes` (planted
#      routes); forl-types `bd_031`, `bd_031_payload` and `bd_031_adapters`
#   5  the catalogue regenerates byte-identically (`generate_refusals.py --check`), its digest is recorded beside its
#      inputs', and it does not depend on row order (`bd_031_catalogue_order`, three shuffles)
#   6  the phase-aware route check on the live registry against the verb table for the current phase exits 0. At WK0
#      that table is the fixture tests/fixtures/bd_031/routes/verbs.toml (registries/verbs.toml arrives with BD-196)
# rch workers do not get planning/ (.rchignore): copy planning/plan_parts/12_partIX.md to <dir>/plan_parts/ and set
# FORL_BD032_INPUTS=<dir> (relative to the repository root), as BD-032's e2e does.
# Output: $OUT/<host triple>/ (default evidence/BD-031/<triple>/): one log per step, each starting with its command, and
# digests.txt (BLAKE3). Absolute paths are written as $CARGO_TARGET_DIR and `.`. Exit 0 only if every step passes;
# otherwise the number of the first failed step, named on stderr. Later steps still run, so one run shows every failure.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_031_refusals: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
JOBS=${FORL_JOB_CORES}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_031_refusals: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD031_OUT:-evidence/BD-031}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
# rch workers receive no .git: the dispatcher passes the commit (AGENTS.md); a git checkout reads it itself.
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
LOGS=()

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
fail() {
  echo "bd_031_refusals: step $1: $2" >&2
  [ "$FAILED" -ne 0 ] || FAILED=$1
}

# run STEP LOG CMD...: run CMD with its command line, revision and budget first in $OUT/LOG; return its exit code.
# A whole test target gets the header a close needs (`xtask lint close-reasons`), with its other arguments on the next
# line. A filtered run keeps its full command, so it can never stand for the whole target.
run() {
  local log="$OUT/$2" command rest=""
  shift 2
  LOGS+=("$log")
  command="$*"
  if [ "$1 $2" = "cargo test" ] && [ "${10:---}" = "--" ]; then
    command="${*:1:6}" rest="${*:7}"
  fi
  {
    echo "# command: $command"
    [ -z "$rest" ] || echo "# arguments: $rest"
    echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
    "$@" 2>&1
  } | scrub > "$log"
  return "${PIPESTATUS[0]}"
}

# test_step STEP LOG PACKAGE TARGET [FILTER]: one test target; it must pass and run at least one test.
test_step() {
  local step=$1 log=$2 pkg=$3 target=$4
  shift 4
  if ! run "$step" "$log" cargo test -p "$pkg" --test "$target" --locked -j "$JOBS" "$@"; then
    fail "$step" "cargo test -p $pkg --test $target failed (see $OUT/$log)"
    return
  fi
  local n
  n=$(grep -E '^test result: ok\.' "$OUT/$log" | awk '{s+=$4} END {print s+0}')
  if [ "$n" -eq 0 ]; then
    fail "$step" "cargo test -p $pkg --test $target ran zero tests"
    return
  fi
  echo "step $step: $pkg $target passed $n test(s)"
}

xtask() { cargo run -q --locked -j "$JOBS" -p xtask -- "$@"; }

# 2: typed rows and §60.9 coverage.
if run 2 lint_registries.txt xtask lint registries; then
  echo "step 2: xtask lint registries exits 0"
else
  fail 2 "xtask lint registries failed (see $OUT/lint_registries.txt)"
fi
test_step 2 test_xtask_bd_031_coverage.txt xtask bd_031 every_section_60_9 -- --nocapture
test_step 2 test_forl_registry_bd_031_roundtrip.txt forl-registry bd_031_roundtrip -- --nocapture

# 3: INV-OWN-07 on the workspace.
if run 3 lint_refusals.txt xtask lint refusals; then
  echo "step 3: xtask lint refusals exits 0"
else
  fail 3 "xtask lint refusals found unregistered raise sites (see $OUT/lint_refusals.txt): $(tail -1 "$OUT/lint_refusals.txt" | cut -c1-300)"
fi

# 4: planted defects and honest controls. The logs name each planted run's failing rule and each round-tripped row.
test_step 4 test_xtask_bd_031.txt xtask bd_031 -- --nocapture --test-threads 1
test_step 4 test_xtask_bd_031_routes.txt xtask bd_031_routes -- --nocapture --test-threads 1
for t in bd_031 bd_031_payload bd_031_adapters; do
  test_step 4 "test_forl_types_$t.txt" forl-types "$t" -- --nocapture --test-threads 1
done

# 5: the catalogue regenerates byte-identically and independently of row order.
if run 5 generate_check.txt python3 scripts/registry/generate_refusals.py --check; then
  echo "step 5: the committed catalogue is what the generator produces"
else
  fail 5 "the committed catalogue is stale (see $OUT/generate_check.txt)"
fi
run 5 catalogue_digest.txt xtask digest crates/forl-types/src/refusal_catalogue_generated.rs registries/refusals.toml \
  registries/aliases.toml || fail 5 "the catalogue digest failed (see $OUT/catalogue_digest.txt)"
test_step 5 test_xtask_bd_031_catalogue_order.txt xtask bd_031_catalogue_order -- --nocapture

# 6: every remedy resolves for its phase, except the ones that ADR-030 leaves to the owner. The test pins that list; the
# lint's own output is kept beside it. BD-196.3 owns the live verb registry (ADR-030, ruling A).
VERBS=registries/verbs.toml
[ -e "$VERBS" ] || VERBS=tests/fixtures/bd_031/routes/verbs.toml
run 6 lint_fix_routes.txt xtask lint fix-routes --verbs "$VERBS"
RC=$?
case $RC in
  0) echo "step 6: every remedy resolves against $VERBS" ;;
  8) test_step 6 test_xtask_bd_031_open_routes.txt xtask bd_031_routes live_remedies_resolve_except_the_five_open_ones ;;
  *) fail 6 "xtask lint fix-routes exited $RC (see $OUT/lint_fix_routes.txt)" ;;
esac

digests=$(xtask digest "${LOGS[@]}" 2>&1) || { echo "bd_031_refusals: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_031_refusals: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_031_refusals: all six steps pass on $TRIPLE; evidence in $OUT"
