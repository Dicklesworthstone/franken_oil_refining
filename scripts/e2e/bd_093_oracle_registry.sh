#!/usr/bin/env bash
# BD-093 end to end: the oracle register as it stands, and copies of it with one planted fault each. No mocks.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and the tests of
#      `bd_093` pass. They offer the run that checked ORC-18's source for T-8's comparison: 601, exit 8
#   2  the register loads at M0, and every answer that follows from its inputs is worked out again without FORL's code
#   3  `xtask check-forl-claims` finds nothing over the committed registers and the tracker
#   4  a row that is SourceOnly and Executable at one arm is refused 902, exit 5; a use at an arm that nobody registered is
#      exit 8; and an answer that somebody changed no longer follows from its inputs
#   5  the plan's table in §64.7 has the rows that the tests compare with the register
# Output: $OUT/<host triple>/ (default evidence/BD-093/<triple>/): test_bd_093.txt, oracle_registry.jsonl with a line for
# every case, receipt.jsonl and digests.txt. FORL_SCRATCH names an existing folder for the copies (default: TMPDIR).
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
[ -n "$TRIPLE" ] || { echo "bd_093: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD093_OUT:-evidence/BD-093}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd093.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }

{
  echo "# command: cargo test -p forl-vv --test bd_093"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-vv --test bd_093 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_093.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_093.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_093: step 1: a test failed or none ran (see $OUT/test_bd_093.txt)" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask --features vv < /dev/null || exit 1
XTASK=$TARGET_DIR/debug/xtask
[ -x "$XTASK" ] || { echo "bd_093: step 1: xtask was not built" >&2; exit 1; }
echo "step 1: $ran tests pass"

python3 -I -B scripts/e2e/bd_093_oracle_registry.py "$XTASK" "$WORK" "$OUT" "$REVISION" "$TRIPLE"
FAILED=$?
[ "$FAILED" -ne 9 ] || { echo "bd_093: the script failed, which says nothing about the register; no receipt is written" >&2; exit 9; }

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-093", "command": "scripts/e2e/bd_093_oracle_registry.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
"$XTASK" receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-093 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml --input oracles=registries/oracles.toml \
  --input gates=registries/gates.toml --artifact test_bd_093="$OUT/test_bd_093.txt" \
  --artifact oracle_registry="$OUT/oracle_registry.jsonl" \
  > /dev/null < /dev/null || { echo "bd_093: the receipt was not written" >&2; exit 2; }
"$XTASK" digest "$OUT"/{test_bd_093.txt,oracle_registry.jsonl,receipt.jsonl} registries/oracles.toml registries/gates.toml \
  tests/fixtures/bd_093/plan_64_7.md Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_093: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
