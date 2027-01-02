#!/usr/bin/env bash
# BD-048 end to end: rights travel with every claim, and a count over two pilots tells neither of them about the other.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and the test catalogue has
#      the digest that the tests name (otherwise 505 digest_mismatch)
#   2  `cargo test -p forl-claim --test bd_048` passes, over 10,000 random histories or more
#   3  the planted cases are refused with the right code and exit, and the honest ones pass
#   4  one pilot's question gets the same line, byte for byte, whether or not a second pilot has claims there
# Output: $OUT/<host triple>/ (default evidence/BD-048/<triple>/): test_bd_048.txt, histories.json, e2e.jsonl with a line for each case,
# receipt.jsonl and digests.txt.
# Exit 0 only if every step holds, otherwise the number of the first one that does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_048: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD048_OUT:-evidence/BD-048}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd048.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$OUT|evidence/BD-048/$TRIPLE|g" -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g"; }

cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
XTASK=$TARGET_DIR/debug/xtask
CATALOGUE=tests/fixtures/bd_048/catalogue/sources.toml
SCENE=crates/forl-claim/tests/bd_048/scene.rs
NAMED=$(sed -n 's/^pub const CATALOGUE: &str = "\([0-9a-f]*\)";$/\1/p' "$SCENE")
[ -n "$NAMED" ] && "$XTASK" digest "$CATALOGUE" < /dev/null | grep -qF "$NAMED" ||
  { echo "{\"refused\": true, \"code\": 505, \"name\": \"digest_mismatch\", \"file\": \"$CATALOGUE\"}"; exit 1; }
echo "step 1: the test catalogue is the one that the tests name"

{
  echo "# revision: $REVISION; host: $TRIPLE"
  echo "# command: cargo test -p forl-claim --test bd_048 -- --nocapture"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-claim --test bd_048 -- --nocapture 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_048.txt"
code=${PIPESTATUS[0]}
# The test harness writes to the same lines, so the record starts anywhere in one.
sed -n 's/.*HISTORIES \({.*}\)$/\1/p' "$OUT/test_bd_048.txt" > "$OUT/histories.json"
cases=$(sed -n 's/.*"cases": \([0-9]*\).*/\1/p' "$OUT/histories.json")
[ "$code" -eq 0 ] && grep -q '^test result: ok\. [1-9]' "$OUT/test_bd_048.txt" && [ "${cases:-0}" -ge 10000 ] ||
  { echo "bd_048: step 2: a test failed or none ran (see $OUT/test_bd_048.txt)" >&2; exit 2; }
echo "step 2: $(sed -n 's/^test result: ok\. \([0-9]* passed\).*/\1/p' "$OUT/test_bd_048.txt"), $cases histories"

cargo build -q --locked -j "$FORL_JOB_CORES" -p forl-claim --example rights < /dev/null || exit 3
RIGHTS=$TARGET_DIR/debug/examples/rights
FAILED=0
: > "$OUT/e2e.jsonl"
# expect STEP CODE NAME ARGS...: a line of the log, and whether the driver said this. CODE 0: allowed.
expect() {
  local step=$1 want=$2 name=$3 said exit wanted=7 ok=true at=$SECONDS refused=null
  shift 3
  said=$("$RIGHTS" "$@" < /dev/null)
  exit=$?
  [ "$want" -eq 0 ] && wanted=0
  [ "$exit" -eq "$wanted" ] || ok=false
  [ "$want" -eq 0 ] || case $said in *"\"code\":$want,"*) refused=$want ;; *) ok=false ;; esac
  printf '{"ts_utc":"%s","bead":"BD-048","step":%s,"test":"%s","host":"%s","revision":"%s","scope":"fixture","input_blake3":"%s","output_sha256":"%s","want":%s,"exit":%s,"refused":%s,"ok":%s,"seconds":%s,"said":%s}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$name" "$TRIPLE" "$REVISION" "$NAMED" \
    "$(printf %s "$said" | python3 -I -c 'import hashlib, sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())')" \
    "$want" "$exit" "$refused" "$ok" "$((SECONDS - at))" "${said:-null}" >> "$OUT/e2e.jsonl"
  [ "$ok" = true ] || { echo "bd_048: step $step: $name: exit $exit, $said" >&2; [ "$FAILED" -ne 0 ] || FAILED=$step; }
}

expect 3 508 "a share-alike map with prices that stay inside is not published" publish SRC:GEO-04 SRC:EIA-15
expect 3 508 "nor packed" pack SRC:GEO-04 SRC:EIA-15
expect 3 0 "the map alone is published under its own licence" publish SRC:GEO-04
expect 3 0 "a TIER-A register is published" publish SRC:EPA-01
expect 3 0 "and packed" pack SRC:EPA-01
expect 3 509 "nothing is fitted to a reference-only assay" fit SRC:ASY-04
expect 3 0 "an assay under an open licence may be fitted" fit SRC:ASY-15
expect 3 508 "a market factor from a price series of the EIA stays inside" factor SRC:EIA-17
expect 3 0 "a factor from a TIER-A register goes out" factor SRC:EPA-01
expect 3 508 "from both together it stays inside" factor SRC:EPA-01 SRC:EIA-17
for what in count absence; do
  expect 3 301 "$what over two pilots, read by the first" "$what" pilot-north
  expect 3 301 "$what over two pilots, read by the second" "$what" pilot-south
  expect 3 301 "$what over two pilots, read by the public" "$what"
  expect 3 0 "$what over two pilots, read by an auditor of both" "$what" pilot-north pilot-south
done
expect 4 0 "one pilot asks about its own claims" ask pilot-north
expect 4 0 "the same with a second pilot's claims beside" ask pilot-north --planted
"$RIGHTS" ask pilot-north > "$WORK/alone" < /dev/null
"$RIGHTS" ask pilot-north --planted > "$WORK/beside" < /dev/null
[ -s "$WORK/alone" ] && cmp -s "$WORK/alone" "$WORK/beside" ||
  { echo "bd_048: step 4: the second pilot's claims change the first one's answer" >&2; [ "$FAILED" -ne 0 ] || FAILED=4; }
[ "$FAILED" -eq 0 ] && echo "steps 3 and 4: $(grep -c '"ok":true' "$OUT/e2e.jsonl") cases as they should be"

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-048", "command": "scripts/e2e/bd_048_rights_propagation.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
"$XTASK" receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-048 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" --verified-by LocalSelfVerified \
  --input Cargo.toml=Cargo.toml --input Cargo.lock=Cargo.lock --input rust-toolchain.toml=rust-toolchain.toml \
  --input catalogue="$CATALOGUE" --input scene="$SCENE" --input tests=crates/forl-claim/tests/bd_048/main.rs \
  --input histories_test=crates/forl-claim/tests/bd_048/histories.rs --input driver=crates/forl-claim/examples/rights.rs \
  --artifact test_bd_048="$OUT/test_bd_048.txt" --artifact histories="$OUT/histories.json" --artifact e2e="$OUT/e2e.jsonl" \
  > /dev/null < /dev/null || { echo "bd_048: the receipt was not written" >&2; exit 2; }
"$XTASK" digest "$OUT"/{test_bd_048.txt,histories.json,e2e.jsonl,receipt.jsonl} Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_048: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
