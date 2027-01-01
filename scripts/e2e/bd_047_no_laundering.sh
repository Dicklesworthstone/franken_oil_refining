#!/usr/bin/env bash
# BD-047 end to end: the laws against laundering evidence, each with a planted claim that is refused and an honest one that passes.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and
#      `cargo test -p forl-claim --test bd_047` passes
#   2  each law has both verdicts: NL-1 to NL-8, LN-1, LN-2, LN-2a, LN-4 and LN-5. LN-3 is about answers and is forl-public's
#   3  100,000 random histories or more broke no law, and each law was broken on purpose and named 1,000 times or more
# Output: $OUT/<host triple>/ (default evidence/BD-047/<triple>/): test_bd_047.txt, liveness.jsonl with a line for each law,
# histories.json (counts and seed), receipt.jsonl and digests.txt.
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
[ -n "$TRIPLE" ] || { echo "bd_047: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD047_OUT:-evidence/BD-047}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd047.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$OUT|evidence/BD-047/$TRIPLE|g" -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g"; }

{
  echo "# revision: $REVISION; host: $TRIPLE"
  echo "# command: cargo test -p forl-claim --test bd_047 -- --nocapture"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-claim --test bd_047 -- --nocapture 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_047.txt"
code=${PIPESTATUS[0]}
[ "$code" -eq 0 ] && grep -q '^test result: ok\. [1-9]' "$OUT/test_bd_047.txt" ||
  { echo "bd_047: step 1: a test failed or none ran (see $OUT/test_bd_047.txt)" >&2; exit 1; }
echo "step 1: $(sed -n 's/^test result: ok\. \([0-9]* passed\).*/\1/p' "$OUT/test_bd_047.txt")"
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
XTASK=$TARGET_DIR/debug/xtask

# The test harness writes to the same lines, so a record starts anywhere in one.
sed -n 's/.*LIVENESS \({.*}\)$/\1/p' "$OUT/test_bd_047.txt" | sort > "$OUT/liveness.jsonl"
sed -n 's/.*HISTORIES \({.*}\)$/\1/p' "$OUT/test_bd_047.txt" > "$OUT/histories.json"
python3 -I -B scripts/e2e/bd_047_no_laundering.py "$OUT/liveness.jsonl" "$OUT/histories.json" < /dev/null
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-047", "command": "scripts/e2e/bd_047_no_laundering.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
"$XTASK" receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-047 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" --verified-by LocalSelfVerified \
  --input Cargo.toml=Cargo.toml --input Cargo.lock=Cargo.lock --input rust-toolchain.toml=rust-toolchain.toml \
  --input histories_test=crates/forl-claim/tests/bd_047/dags.rs --input laws_test=crates/forl-claim/tests/bd_047/main.rs \
  --artifact test_bd_047="$OUT/test_bd_047.txt" --artifact liveness="$OUT/liveness.jsonl" --artifact histories="$OUT/histories.json" \
  > /dev/null < /dev/null || { echo "bd_047: the receipt was not written" >&2; exit 2; }
"$XTASK" digest "$OUT"/{test_bd_047.txt,liveness.jsonl,histories.json,receipt.jsonl} Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_047: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
