#!/usr/bin/env bash
# BD-139.2 end to end: three years of a refiner's fuel obligation, kept from outside through `rfs_account`. No mocks: the standards that ship
# (crates/forl-rulebook/packs/rfs-2025-2027.json), a made-up account, and the program that reads both from their files.
#
# Steps (bead BD-139.2, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> exit 2), and the program builds
#   2  the tests of the obligation pass, and more than none ran
#   3  the three years settle: a fifth of old RINs is taken, a deficit is carried once and cleared, and every standard names its publication
#   4  each limit refuses with 704, exit 7, once the same account oversteps it: one old RIN too many, a RIN two years old, a deficit left open, a D7 counted both ways
#   5  the cheapest purchase costs $9.3051 a barrel by the plan's made-up standards, where a price for each category comes to $16.51, and $12.432714 by those of 2026
#   6  a price of -$0.01, NaN or infinity is refused with 106, exit 3, before anything is reckoned, and a price of nothing is taken
#   7  nothing lies under the crate but what may, and none of that is a solver; a list with one more crate in it fails the same check
#   8  the same account gives the same bytes twice
# Output: $FORL_BD139_2_OUT/<host triple>/ (default evidence/BD-139.2/<triple>/): one file per answer, e2e.jsonl, refusal.jsonl, gate.jsonl (G-REG-05) and digests.txt.
# Exit 0 only if every step passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_139_2: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_139_2: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD139_2_OUT:-evidence/BD-139.2}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
PACK=crates/forl-rulebook/packs/rfs-2025-2027.json
YEARS=crates/forl-rulebook/tests/fixtures/bd_139_2/three_years.txt
: > "$OUT/e2e.jsonl"
: > "$OUT/refusal.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# step NUMBER WHAT CODE FILE START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_139_2: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-139.2","test":"bd_139_2_rfs","step":%s,"what":"%s","exit":%s,"verdict":"%s","output":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
said() { python3 -I -B scripts/e2e/bd_139_2_rfs.py "$@"; }
# ask NAME WANTED_EXIT STEPS [PACK]: the program's answer in NAME.jsonl; 0 only if it ended with WANTED_EXIT.
ask() {
  local file="$OUT/$1.jsonl" wanted=$2 code
  shift 2
  "$ACCOUNT" "$@" > "$file" 2>&1 < /dev/null
  code=$?
  [ "$code" -eq "$wanted" ] || { echo "bd_139_2: exit $code, not $wanted: rfs_account $*" >&2; return 1; }
}
# breach NAME KEY SUBCASE: the account of NAME.txt is refused with 704 at its last step.
breach() {
  said "$1" "$YEARS" "$OUT/$1.txt" && ask "$1" 7 "$OUT/$1.txt" && said refused "$OUT/$1.jsonl" 704 7 "$2" "$3" "$OUT/refusal.jsonl"
}

at=$SECONDS
cargo build --locked -j "$FORL_JOB_CORES" -p forl-rulebook --example rfs_account 2>&1 < /dev/null | scrub > "$OUT/build.txt"
code=${PIPESTATUS[0]}
step 1 "the program builds" "$code" build.txt "$at"
[ "$code" -eq 0 ] || exit 1
ACCOUNT=$TARGET_DIR/debug/examples/rfs_account

at=$SECONDS
cargo test --locked -j "$FORL_JOB_CORES" -p forl-rulebook --test bd_139 --test bd_139_2 2>&1 < /dev/null | scrub > "$OUT/test_bd_139_2.txt"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_139_2.txt"; code=$?; }
step 2 "the tests of the obligation pass" "$code" test_bd_139_2.txt "$at"

at=$SECONDS
ask three_years 0 "$YEARS" && said settled "$OUT/three_years.jsonl"
step 3 "three years settle" "$?" three_years.jsonl "$at"

at=$SECONDS
bad=0
breach one_too_old hard_requirement_breach "" || bad=1
breach two_years_old hard_requirement_breach credit_vintage_ineligible || bad=1
breach short_again hard_requirement_breach deficit_carry_prohibited || bad=1
breach d7_both_ways hard_requirement_breach "" || bad=1
step 4 "each limit refuses" "$bad" refusal.jsonl "$at"

at=$SECONDS
said toy_pack "$PACK" "$OUT/toy_pack.json" && said prices "$OUT/cost.txt" "3.00 2.00 1.95 1.20" && said prices "$OUT/cost_2026.txt" "3.00 1.95 1.95 1.79" &&
  ask cost 0 "$OUT/cost.txt" "$OUT/toy_pack.json" && said costs "$OUT/cost.jsonl" 9305100 16506000 &&
  ask cost_2026 0 "$OUT/cost_2026.txt" && said costs "$OUT/cost_2026.jsonl" 12432714 22197840
step 5 "one RIN is paid for once" "$?" cost.jsonl "$at"

at=$SECONDS
bad=0
for price in -0.01 NaN inf; do
  said prices "$OUT/price_$price.txt" "3.00 2.00 1.95 $price" && ask "price_$price" 3 "$OUT/price_$price.txt" &&
    said refused "$OUT/price_$price.jsonl" 106 3 outside_validity_box credit_price_outside_domain "$OUT/refusal.jsonl" || bad=1
done
said prices "$OUT/price_0.txt" "0 0 0 0" && ask price_0 0 "$OUT/price_0.txt" && said costs "$OUT/price_0.jsonl" 0 0 || bad=1
step 6 "a price that is none is refused first" "$bad" refusal.jsonl "$at"

at=$SECONDS
cargo tree --locked -p forl-rulebook -e normal --prefix none 2> "$OUT/tree_error.txt" < /dev/null | sed -e 's/ (.*//' | sort -u > "$OUT/tree.txt"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said tree "$OUT/tree.txt"; code=$?; }
if [ "$code" -eq 0 ]; then
  { cat "$OUT/tree.txt"; echo "fsci-opt v0.1.0"; } > "$OUT/tree_planted.txt"
  if said tree "$OUT/tree_planted.txt" 2> /dev/null; then code=1; fi
fi
step 7 "no solver lies under the crate" "$code" tree.txt "$at"

at=$SECONDS
ask three_years_again 0 "$YEARS" && cmp "$OUT/three_years.jsonl" "$OUT/three_years_again.jsonl"
step 8 "the same account gives the same bytes" "$?" three_years_again.jsonl "$at"

said gate "$OUT/e2e.jsonl" "$OUT/refusal.jsonl" "$OUT" "$OUT/gate.jsonl" "$PACK" "$YEARS" || exit 2
said digests "$PACK" "$YEARS" "$OUT"/*.jsonl "$OUT"/*.json "$OUT"/tree.txt | scrub > "$OUT/digests.txt" || exit 2
if [ "$FAILED" -ne 0 ]; then
  echo "bd_139_2: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_139_2: all eight steps pass on $TRIPLE; evidence in $OUT"
