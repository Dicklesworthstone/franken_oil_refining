#!/usr/bin/env bash
# BD-046 end to end: claims as files, honest ones and planted ones, read by a real program. No mocks.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and forl-claim's
#      tests pass in both builds, as every crate gets it and with `c0-exact` as a ledger's crate gets it
#   2  `xtask lint deps` and `lint milestone` find nothing: forl-claim reaches no store, and only ledgers make exact integers
#   3  each file of tests/fixtures/bd_046 gives what claims.tsv says: the recorded claim id, or the refusal with its exit
#   4  this machine writes the same bytes as the committed files. Both architectures run this, so their ids agree
# Output: $OUT/<host triple>/ (default evidence/BD-046/<triple>/): test_bd_046.txt, e2e.jsonl with a line for every case,
# receipt.jsonl and digests.txt. FORL_SCRATCH names an existing folder for the fresh files (default: TMPDIR).
# Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script itself failed).
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_046: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD046_OUT:-evidence/BD-046}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd046.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$OUT|evidence/BD-046/$TRIPLE|g" -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }

{
  echo "# revision: $REVISION; host: $TRIPLE"
  for features in "" c0-exact; do
    echo "# command: cargo test -p forl-claim --features \"$features\""
    # shellcheck disable=SC2086 # no feature, no words
    cargo test --locked -j "$FORL_JOB_CORES" -p forl-claim ${features:+--features "$features"} 2>&1 < /dev/null || exit 1
  done
} | scrub > "$OUT/test_bd_046.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_046.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_046: step 1: a test failed or none ran (see $OUT/test_bd_046.txt)" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
cargo build -q --locked -j "$FORL_JOB_CORES" -p forl-claim --example read_claim < /dev/null || exit 1
XTASK=$TARGET_DIR/debug/xtask
READ=$TARGET_DIR/debug/examples/read_claim
[ -x "$XTASK" ] && [ -x "$READ" ] || { echo "bd_046: step 1: xtask or read_claim was not built" >&2; exit 1; }
echo "step 1: $ran tests pass"

python3 -I -B scripts/e2e/bd_046_claim_core.py "$XTASK" "$READ" "$WORK" "$OUT" "$REVISION" "$TRIPLE"
FAILED=$?
[ "$FAILED" -ne 9 ] || { echo "bd_046: the script failed, which says nothing about the claims; no receipt is written" >&2; exit 9; }

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-046", "command": "scripts/e2e/bd_046_claim_core.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
"$XTASK" receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-046 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.toml=Cargo.toml --input Cargo.lock=Cargo.lock --input rust-toolchain.toml=rust-toolchain.toml \
  --input claims=tests/fixtures/bd_046/claims.tsv \
  --artifact test_bd_046="$OUT/test_bd_046.txt" --artifact e2e="$OUT/e2e.jsonl" \
  > /dev/null < /dev/null || { echo "bd_046: the receipt was not written" >&2; exit 2; }
"$XTASK" digest "$OUT"/{test_bd_046.txt,e2e.jsonl,receipt.jsonl} tests/fixtures/bd_046/* Cargo.lock \
  < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_046: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
