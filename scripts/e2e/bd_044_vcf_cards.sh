#!/usr/bin/env bash
# BD-044 end to end: a tank of oil becomes a net standard volume, by the public equation and by an operator's own table.
# No mocks: the test program of forl-qty, and xtask's example `standard_volume`, which reads the table from its file. The table
# is made up, and says so.
#
# Steps (bead BD-044):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2)
#   2  `cargo test -p forl-qty --test bd_044` passes, and ran more than no tests, and what must not compile (a balance of
#      volumes) does not; the digests are those of every other host whose evidence lies beside this one's
#   3  what the tests refused had its code and exit: 101, 102, 105, 106 and 209
#   4  the worked example of plan §20.5 by the public equation gives 98,855 and 98,361 bbl without custody grade; asked for a
#      ticket it gives the same with 209 (exit 3), though a table lies in the folder that nobody named
#   5  by the operator's table the same oil gets custody grade; one byte changed after the table was installed, or another
#      table's digest, and it is the public equation again, with 209
#   6  (where strace is) no run of 4 opened a table, and those of 5 opened only the one that was named
# Output: $FORL_BD044_OUT/<host triple>/ (default evidence/BD-044/<triple>/): the log, e2e.jsonl, refusals.jsonl, chain.jsonl,
# golden_digests.txt (the same on every host) and digests.txt. Exit 0 only if every step passes; otherwise the number of the
# first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_044: step 1: 919: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_044: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD044_OUT:-evidence/BD-044}/$TRIPLE
mkdir -p "$OUT" && OUT=$(cd "$OUT" && pwd) || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
LOG=test_bd_044.txt
: > "$OUT/e2e.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# step NUMBER WHAT CODE LOG START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_044: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-044","step":%s,"what":"%s","exit":%s,"verdict":"%s","log":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
said() { python3 -I "$HERE/scripts/e2e/bd_044_vcf_cards.py" "$@"; }

at=$SECONDS
env -u FORL_JOB_CORES bash "scripts/e2e/${0##*/}" 2>&1 | scrub > "$OUT/budget.txt"
[ "${PIPESTATUS[0]}" -eq 2 ] && grep -q "919: the job budget is undeclared" "$OUT/budget.txt"
step 1 "a run without a job budget is refused" "$?" budget.txt "$at"

at=$SECONDS
{
  echo "# command: cargo test -p forl-qty --test bd_044 --locked -j $FORL_JOB_CORES -- --nocapture --test-threads 1"
  echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
  cargo test -p forl-qty --test bd_044 --locked -j "$FORL_JOB_CORES" -- --nocapture --test-threads 1 2>&1 < /dev/null &&
    cargo test -p forl-qty --doc --locked -j "$FORL_JOB_CORES" 2>&1 < /dev/null
} | scrub > "$OUT/$LOG"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said ran "$OUT/$LOG"; code=$?; }
sed -n 's/^.*BD044-REFUSAL //p' "$OUT/$LOG" | sort -u > "$OUT/refusals.jsonl"
sed -n 's/^.*BD044-DIGEST //p' "$OUT/$LOG" | sort -u > "$OUT/golden_digests.txt"
[ -s "$OUT/golden_digests.txt" ] || code=1
others=0
for other in "$OUT"/../*/golden_digests.txt; do
  [ "$other" -ef "$OUT/golden_digests.txt" ] && continue
  others=$((others + 1))
  cmp -s "$other" "$OUT/golden_digests.txt" || {
    echo "bd_044: $TRIPLE differs from $other:" >&2
    diff "$other" "$OUT/golden_digests.txt" >&2
    code=1
  }
done
step 2 "the tests of the cards pass, with the digests of $others other hosts" "$code" "$LOG" "$at"

at=$SECONDS
said refusals "$OUT/refusals.jsonl"
step 3 "ideal volumes, wrong steps, inputs outside a card and tickets without a table are refused" "$?" refusals.jsonl "$at"

# A folder with two tables in it. The names are what somebody would look for who wanted to help.
SITE=$(mktemp -d "$TARGET_DIR/bd_044.XXXXXX") || exit 2
trap 'rm -rf "$SITE"' EXIT
for name in api_mpms_11_1.tsv operator.tsv; do
  printf 'forl.vcf_table.v1\ntemperature_degF\tdensity_60_kg_m3\tgauge_psi\tctpl\n80\t850\t0\t0.98500\n' > "$SITE/$name" || exit 2
done
digest=$(cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- digest "$SITE/operator.tsv" < /dev/null | grep -Eo '[0-9a-f]{64}')
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask --example standard_volume > "$OUT/build.txt" 2>&1 < /dev/null
built=$?
PROGRAM=$TARGET_DIR/debug/examples/standard_volume
TRACE=
command -v strace > /dev/null && TRACE=yes
: > "$SITE/chain.jsonl"
# chain NAME WANTED_EXIT ARG...: 100,000 bbl at 80 °F with 200 of water, 850 kg/m³ and 0.5 % of S&W, in the folder of the tables.
chain() {
  local name=$1 wanted=$2 got
  shift 2
  (cd "$SITE" && ${TRACE:+strace -f -e trace=open,openat -o "$SITE/$name.trace"} "$PROGRAM" 100000 200 80 850 0 50 "$@" > "$name.json" 2> "$name.err")
  got=$?
  printf '{"run":"%s","exit":%s,"result":%s}\n' "$name" "$got" "$(cat "$SITE/$name.json" | grep . || echo null)" >> "$SITE/chain.jsonl"
  sed "s|^|$name: |" "$SITE/$name.err" >> "$OUT/build.txt"
  [ "$got" -eq "$wanted" ] || { echo "bd_044: $name: exit $got, not $wanted" >&2; return 1; }
}

at=$SECONDS
code=$built
chain open 0 || code=1
chain open_ticket 3 --ticket || code=1
[ "$code" -ne 0 ] || { said open "$SITE/chain.jsonl"; code=$?; }
step 4 "the public equation gives the volumes of the plan and no custody grade" "$code" chain.jsonl "$at"

at=$SECONDS
code=0
[ -n "$digest" ] || code=1
chain table 0 --ticket --table operator.tsv --digest "$digest" --fixture || code=1
cp "$SITE/operator.tsv" "$SITE/changed.tsv" && printf '82\t850\t0\t0.98400\n' >> "$SITE/changed.tsv" || code=1
chain changed 3 --ticket --table changed.tsv --digest "$digest" --fixture || code=1
chain other_digest 3 --ticket --table operator.tsv --digest "$(printf '0%.0s' {1..64})" --fixture || code=1
chain missing 5 --ticket --table nowhere.tsv --digest "$digest" --fixture || code=1
[ "$code" -ne 0 ] || { said table "$SITE/chain.jsonl" "$digest"; code=$?; }
cp "$SITE/chain.jsonl" "$OUT/chain.jsonl" || code=1
step 5 "the operator's table gives custody grade, and no other bytes do" "$code" chain.jsonl "$at"

if [ -n "$TRACE" ]; then
  at=$SECONDS
  said opened "$SITE" > "$OUT/opened.txt" 2>&1
  step 6 "no run opened a table that was not named" "$?" opened.txt "$at"
else
  echo "step 6: left out, because this host has no strace"
fi

rm -f "$OUT/digests.txt"
digests=$(cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- digest tests/fixtures/bd_044/values.tsv Cargo.lock \
  "$OUT"/*.txt "$OUT"/*.jsonl 2>&1) || { echo "bd_044: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_044: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_044: every step passes on $TRIPLE, with the digests of $others other hosts; evidence in $OUT"
