#!/usr/bin/env bash
# BD-033 end to end: budgets, cancellation, entropy, scratch quotas and the seed tree of forl-runtime, with real runs.
#
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); without it this script refuses with
#      919 and exit 2, and it checks that on itself
#   2  cargo test -p forl-runtime --test bd_033, and the examples in the documentation, of which some must not compile
#   3  the lab scenarios over the seeds 0 to 999, every seed that ever failed (tests/fixtures/bd_033/failed_seeds.txt) and a
#      window that the commit chooses. Exit 8 if a run breaks an invariant, or if the fixed seeds meet fewer kinds of schedule
#      than in the receipt in OUT/lab_coverage/ and FORL_COVERAGE_ADR names no ADR that accepts it. A receipt that cannot be
#      read is no missing receipt: exit 8. A failing seed stands in e2e.jsonl with what it broke
#   4  the seed tree's digests against the committed golden and against the other machine's, if OUT has them. Exit 8 if not
#   5  the production runtime with the system's entropy (0) and with a planted seeded source (719, exit 3)
#   6  a job within its budget (0), without one (919, exit 2), over it (903, exit 4), one byte over its scratch quota on the big
#      disk and on the build disk (903, exit 4, and no file is left)
#
# Needs $BUILD_SSD and $BIG_SCRATCH, each a folder that can be written to. Output under OUT (default evidence/BD-033):
# e2e.jsonl, refusal.jsonl, perf.jsonl, seed_tree.txt, test_bd_033.txt, doc.txt and digests.txt in OUT/<host triple>/, and
# lab_coverage/<scenario>-<host triple>.json. Ends with 0 only if every step held.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_033: step 1: 919 job_budget_undeclared: $v is not set" >&2
    exit 2
  fi
done
for v in BUILD_SSD BIG_SCRATCH; do
  [ -d "${!v:-}" ] && [ -w "${!v}" ] || { echo "bd_033: \$$v names no folder that can be written to" >&2; exit 2; }
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_033: rustc names no host" >&2; exit 2; }
COMMIT=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD)} || exit 2
OUT=${FORL_BD033_OUT:-evidence/BD-033}
HERE=$OUT/$TRIPLE
mkdir -p "$HERE" "$OUT/lab_coverage" || exit 2
: > "$HERE/e2e.jsonl"; : > "$HERE/refusal.jsonl"; : > "$HERE/perf.jsonl"
PROBLEMS=0

sha() { python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"; }
LOCK=$(sha Cargo.lock)

# note STEP TEST WANTED GOT REFUSAL SECONDS OUTPUT-FILE [FAILURES]: one line of e2e.jsonl, and a problem if the exit code is
# another one. FAILURES is a JSON list of what the lab found, each with its seed.
note() {
  printf '{"ts_utc":"%s","bead":"BD-033","step":%s,"test":"%s","commit":"%s","lockfile_sha256":"%s","output_sha256":"%s","wanted":%s,"exit":%s,"refusal":%s,"seconds":%s,"failures":%s,"host":"%s","scope":"wk0"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$COMMIT" "$LOCK" "$(sha "$7")" "$3" "$4" "$5" "$6" "${8:-[]}" "$TRIPLE" >> "$HERE/e2e.jsonl"
  [ "$3" = "$4" ] || problem "step $1: $2 ended with $4, not with $3"
}
problem() { echo "bd_033: $1" >&2; PROBLEMS=$((PROBLEMS + 1)); }

# 1
env -u FORL_JOB_CORES bash "$0" > "$HERE/no-budget.txt" 2>&1
note 1 no_budget_declared 2 $? 919 0 "$HERE/no-budget.txt"
command grep -q "919 job_budget_undeclared" "$HERE/no-budget.txt" || problem "step 1: the refusal does not name 919"

# 2
T=$SECONDS
{
  echo "# command: cargo test -p forl-runtime --test bd_033"
  echo "# revision: $COMMIT; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-runtime --test bd_033 2>&1 | command grep -E "^(test|running) |^error|panicked"
} > "$HERE/test_bd_033.txt"
command grep -q "^test result: ok" "$HERE/test_bd_033.txt"
note 2 cargo_test_bd_033 0 $? null $((SECONDS - T)) "$HERE/test_bd_033.txt"

cargo test --locked -j "$FORL_JOB_CORES" -p forl-runtime --doc > "$HERE/doc.txt" 2>&1
note 2 cargo_test_doc 0 $? null 0 "$HERE/doc.txt"

TEST=$(cargo test --locked -j "$FORL_JOB_CORES" -p forl-runtime --test bd_033 --no-run 2>&1 | sed -n 's/^ *Executable .*(\(.*\))$/\1/p')
[ -f "$TEST" ] || problem "step 2: the test binary is not to be found: $TEST"
cargo build --locked -j "$FORL_JOB_CORES" -q -p forl-runtime --example bd_033 || { echo "bd_033: the example does not build" >&2; exit 1; }
BIN=${CARGO_TARGET_DIR:-$PWD/target}/debug/examples/bd_033

# 3
for scenario in drain commit; do
  receipt=$OUT/lab_coverage/$scenario-$TRIPLE.json
  prior=()
  if [ -e "$receipt" ]; then
    words=$(python3 -I -c 'import json,sys; r = json.load(open(sys.argv[1])); print(r["asupersync_version"], r["explorer_config_digest"], int(r["fixed_unique_classes"]))' "$receipt") ||
      { echo "bd_033: step 3: the prior receipt $receipt cannot be read" >&2; exit 8; }
    read -r -a prior <<< "$words"
    [ -z "${FORL_COVERAGE_ADR:-}" ] || prior+=("$FORL_COVERAGE_ADR")
  fi
  T=$SECONDS
  "$BIN" lab "$scenario" "$COMMIT" ${prior[@]+"${prior[@]}"} > "$HERE/lab-$scenario.txt" 2>&1
  code=$?
  found=$(command grep '"fixed_unique_classes"' "$HERE/lab-$scenario.txt" | python3 -I -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["failures"]))') ||
    { found='["the sweep gave no receipt"]'; problem "step 3: $scenario gave no receipt"; }
  note 3 "lab_$scenario" 0 "$code" null $((SECONDS - T)) "$HERE/lab-$scenario.txt" "$found"
  command grep '"runs_per_second"' "$HERE/lab-$scenario.txt" | sed "s/}\$/,\"mem_gb_declared\":$FORL_JOB_MEM_GB}/" >> "$HERE/perf.jsonl"
  [ "$code" -ne 0 ] || { command grep '"fixed_unique_classes"' "$HERE/lab-$scenario.txt" > "$receipt.new" && mv "$receipt.new" "$receipt"; }
  command grep -v '"runs_per_second"' "$HERE/lab-$scenario.txt"
done

# 4
"$BIN" seed-tree > "$HERE/seed_tree.txt"
note 4 seed_tree 0 $? null 0 "$HERE/seed_tree.txt"
read -r stream digest < "$HERE/seed_tree.txt"
command grep -q "\"stream_id\": \"$stream\"" tests/fixtures/bd_033/seed_tree_golden.json &&
  command grep -q "\"stream_digest\": \"$digest\"" tests/fixtures/bd_033/seed_tree_golden.json ||
  { echo "bd_033: step 4: $TRIPLE gives $stream $digest, not the golden digests" >&2; exit 8; }
for other in "$OUT"/*/seed_tree.txt; do
  cmp -s "$other" "$HERE/seed_tree.txt" || { echo "bd_033: step 4: $other: $(cat "$other"); $TRIPLE: $stream $digest" >&2; exit 8; }
done

# 5 and 6
ROOM=$(mktemp -d "$BIG_SCRATCH/bd_033.XXXXXX") && SSD=$(mktemp -d "$BUILD_SSD/bd_033.XXXXXX") || exit 2
fixture() { # STEP NAME EXIT CODE
  BIG_SCRATCH=$ROOM BUILD_SSD=$SSD "$BIN" "$2" > "$HERE/fixture.txt" 2>&1
  note "$1" "$2" "$3" $? "$4" 0 "$HERE/fixture.txt"
  if [ "$4" != null ]; then
    command grep -q "\"exit\":$3,\"code\":$4," "$HERE/fixture.txt" || problem "step $1: $2 does not refuse with $4"
    cat "$HERE/fixture.txt" >> "$HERE/refusal.jsonl"
  fi
}
fixture 5 entropy-honest 0 null
fixture 5 entropy-planted 3 719
fixture 6 honest 0 null
fixture 6 undeclared 2 919
fixture 6 over-budget 4 903
fixture 6 scratch-overrun 4 903
fixture 6 no-build-ssd 4 903
command grep -q '"subcase":"runtime_entropy_mismatch"' "$HERE/refusal.jsonl" || problem "step 5: 719 has not its subcase"
command grep -q 'Scratch(BigScratch) budget exhausted: limit 1048576, already charged 1048576, requested 1' "$HERE/refusal.jsonl" ||
  problem "step 6: the refusal does not name the root, its quota and the bytes"
# rmdir takes only an empty folder away: a file left behind is a problem.
rmdir "$ROOM" "$SSD" || problem "step 6: a refused write left a file"

{
  echo "sha256 $LOCK Cargo.lock"
  echo "sha256 $(sha "$TEST") test bd_033"
  echo "sha256 $(sha "$BIN") example bd_033"
  for scenario in drain commit; do echo "sha256 $(sha "$OUT/lab_coverage/$scenario-$TRIPLE.json") lab_coverage/$scenario-$TRIPLE.json"; done
  for f in e2e.jsonl refusal.jsonl perf.jsonl seed_tree.txt test_bd_033.txt doc.txt; do echo "sha256 $(sha "$HERE/$f") $f"; done
} > "$HERE/digests.txt"
echo "problems: $PROBLEMS"
[ "$PROBLEMS" -eq 0 ]
