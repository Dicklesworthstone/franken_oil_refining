#!/usr/bin/env bash
# BD-096 end to end: 365 planning problems of 500 rows and 1,500 columns, each solved cold and by one thread on each admitted
# solver, and what that says of BET-06. The spike is a crate of its own, spikes/spike_b_lp/, outside the workspace.
#
# Steps (bead BD-096):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2)
#   2  the tests of the spike pass, and ran more than no tests
#   3  the generator in Rust and the one in Python write the same 365 problems, byte for byte
#   4  the frozen optima are proved in exact fractions, without a solver; a line with another basis is refused (exit 8)
#   5  every admitted solver ran all 365 problems, and the results give a verdict; one result fewer gives none
#   6  neither the spike nor any crate of production links Clarabel (`xtask check-deps`, OPEN-OWN-17)
# A verdict against BET-06 is a result and no failure of this script.
# Step 5 measures. FORL_BD096_CORE names the core for it (default 0). Nothing else should run there. FORL_BD096_CASES may
# lower the number of problems for a trial, and step 5 then fails, since an incomplete matrix shows nothing.
# Output: $FORL_BD096_OUT/<host triple>/ (default evidence/BD-096/<triple>/): the logs, machine.txt, e2e.jsonl,
# results-<solver>.jsonl, verdict.jsonl, golden_digests.txt (the same on every host) and digests.txt. Exit 0 only if every step
# passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_096: step 1: 919: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_096: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD096_OUT:-evidence/BD-096}/$TRIPLE
mkdir -p "$OUT" && OUT=$(cd "$OUT" && pwd) || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
SPIKE=spikes/spike_b_lp
CASES=${FORL_BD096_CASES:-365}
CORE=${FORL_BD096_CORE:-0}
FAILED=0
: > "$OUT/e2e.jsonl"
# numpy must not take more cores than the budget gives: the proofs share them out themselves.
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# step NUMBER WHAT CODE LOG START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_096: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-096","step":%s,"what":"%s","exit":%s,"verdict":"%s","log":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
# alone COMMAND...: on the one core, where the host can hold a process to it.
alone() {
  if command -v taskset > /dev/null; then taskset -c "$CORE" "$@"; else "$@"; fi
}

at=$SECONDS
env -u FORL_JOB_CORES bash "scripts/e2e/${0##*/}" 2>&1 | scrub > "$OUT/budget.txt"
[ "${PIPESTATUS[0]}" -eq 2 ] && grep -q "919: the job budget is undeclared" "$OUT/budget.txt"
step 1 "a run without a job budget is refused" "$?" budget.txt "$at"

at=$SECONDS
{
  echo "# command: cargo test --manifest-path $SPIKE/Cargo.toml --release --locked -j $FORL_JOB_CORES"
  echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
  cargo test --manifest-path "$SPIKE/Cargo.toml" --release --locked -j "$FORL_JOB_CORES" 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_096.txt"
code=${PIPESTATUS[0]}
grep -Eq '^test result: ok\. [1-9][0-9]* passed; 0 failed' "$OUT/test_bd_096.txt" || code=1
step 2 "the tests of the spike pass" "$code" test_bd_096.txt "$at"

cargo build -q --manifest-path "$SPIKE/Cargo.toml" --release --locked -j "$FORL_JOB_CORES" > "$OUT/build.txt" 2>&1 < /dev/null
built=$?
PROGRAM=$TARGET_DIR/release/spike-b-lp
WORK=$(mktemp -d "$TARGET_DIR/bd_096.XXXXXX") || exit 2
trap 'rm -rf "$WORK"' EXIT

at=$SECONDS
code=$built
"$PROGRAM" text > "$WORK/rust.txt" 2>> "$OUT/build.txt" || code=1
python3 -B "$SPIKE/oracle/family.py" > "$WORK/python.txt" 2>> "$OUT/build.txt" || code=1
[ "$(grep -c '^case ' "$WORK/rust.txt")" -eq 365 ] || code=1
cmp "$WORK/rust.txt" "$WORK/python.txt" >> "$OUT/build.txt" 2>&1 || code=1
"$PROGRAM" catalogue | cmp - "$SPIKE/catalogue.tsv" >> "$OUT/build.txt" 2>&1 || code=1
step 3 "two generators write the same 365 problems" "$code" build.txt "$at"

at=$SECONDS
code=0
python3 -B "$SPIKE/oracle/reference.py" verify "$SPIKE/reference.txt" > "$OUT/reference.txt" 2>&1 || code=1
grep -q '^365 of 365 optima are proved$' "$OUT/reference.txt" || code=1
# The fourth problem with the basis of the fifth, which is a basis there too.
awk 'NR == 4 { four = $0 } NR == 5 { split(four, a, " "); print a[1], a[2], a[3], a[4], a[5], $6 }' "$SPIKE/reference.txt" > "$WORK/four.txt"
sed "4s|.*|$(cat "$WORK/four.txt")|" "$SPIKE/reference.txt" > "$WORK/planted.txt"
python3 -B "$SPIKE/oracle/reference.py" verify "$WORK/planted.txt" 3 4 >> "$OUT/reference.txt" 2>&1
[ $? -eq 8 ] || code=1
step 4 "the frozen optima are proved without a solver" "$code" reference.txt "$at"

at=$SECONDS
code=0
{
  echo "cores: $(getconf _NPROCESSORS_ONLN); load before: $(uptime | sed 's/.*load average[s]*: *//')"
  if [ -r /proc/cpuinfo ]; then sed -n '/^model name/{s/.*: //p;q}' /proc/cpuinfo; else sysctl -n machdep.cpu.brand_string; fi
  rustc -vV
} > "$OUT/machine.txt" 2>&1
results=()
for solver in fsci-opt/simplex fsci-opt/interior fmine-lp/pdlp; do
  file="$OUT/results-${solver//\//-}.jsonl"
  alone "$PROGRAM" run "$solver" 0 "$CASES" > "$file" 2>> "$OUT/build.txt" || code=1
  [ "$(wc -l < "$file")" -eq 365 ] || code=1
  results+=("$file")
done
echo "load after: $(uptime | sed 's/.*load average[s]*: *//')" >> "$OUT/machine.txt"
"$PROGRAM" judge "${results[@]}" > "$OUT/verdict.jsonl" 2>> "$OUT/build.txt" || code=1
grep -Eq '"verdict":"(Holds|PulledForward)' "$OUT/verdict.jsonl" || code=1
for file in "${results[@]}"; do sed '$d' "$file" > "$WORK/$(basename "$file")"; done
"$PROGRAM" judge "$WORK"/results-*.jsonl 2>> "$OUT/build.txt" | grep -q '"verdict":"Open' || code=1
step 5 "every admitted solver ran all 365 problems, and there is a verdict" "$code" verdict.jsonl "$at"

at=$SECONDS
code=0
cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- check-deps 2>&1 < /dev/null | scrub > "$OUT/check_deps.txt"
[ "${PIPESTATUS[0]}" -eq 0 ] || code=1
for lock in Cargo.lock "$SPIKE/Cargo.lock"; do
  echo "$lock: $(grep -ci '^name = "clarabel' "$lock") packages of Clarabel"
done >> "$OUT/check_deps.txt"
[ "$(grep -c ': 0 packages of Clarabel$' "$OUT/check_deps.txt")" -eq 2 ] || code=1
step 6 "nothing links Clarabel" "$code" check_deps.txt "$at"

rm -f "$OUT/digests.txt"
# What must be the same on every host: the problems and their optima. The times are each host's own.
golden=$(cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- digest "$WORK/rust.txt" "$SPIKE/catalogue.tsv" "$SPIKE/reference.txt" 2>&1) ||
  { echo "bd_096: the evidence digests failed: $golden" >&2; exit 2; }
printf '%s\n' "$golden" | grep -Eo '[0-9a-f]{64}' > "$OUT/golden_digests.txt"
for other in "$OUT"/../*/golden_digests.txt; do
  [ "$other" -ef "$OUT/golden_digests.txt" ] && continue
  cmp -s "$other" "$OUT/golden_digests.txt" || {
    echo "bd_096: $TRIPLE differs from $other" >&2
    [ "$FAILED" -ne 0 ] || FAILED=3
  }
done
digests=$(cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- digest "$SPIKE/Cargo.lock" "$OUT"/*.txt "$OUT"/*.jsonl 2>&1) ||
  { echo "bd_096: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_096: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_096: every step passes on $TRIPLE; evidence in $OUT"
