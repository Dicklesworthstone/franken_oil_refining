#!/usr/bin/env bash
# BD-094 end to end: how fast the L1 world runs, and how long 64 forks of it take (G-SP-03a and G-SP-03b, two numbers that nobody adds up).
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and the spike and its tests are
#      built and run outside the workspace
#   2  the program without a job budget: 919, exit 2; with too little work: 903, exit 4, and no rate
#   3  the world without one of its five stages: recorded as invalid, without a rate, exit 0
#   4  the whole world for DAYS days by the hour: the rate, exit 0 whatever it is
#   5  64 forks of 30 days on the Day clock: reportable with 8 cores, otherwise the reason is recorded, exit 0
# DAYS is the first argument (default 365). The half-day run of §70.4 takes as many as half a day of one core simulates.
# FORL_SPIKE_OPTIMIZED=1 says that one optimization cycle is done: only then may a rate below 30 open BD-095.
# Output: $OUT/<host triple>/ (default evidence/BD-094/<triple>/): test_bd_094.txt, perf.jsonl, refusal.jsonl, e2e.jsonl, receipt.jsonl.
# FORL_SCRATCH names an existing folder on the disk that takes the journal (default: TMPDIR).
# Exit 0 only if every step holds, otherwise the number of the first one that does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
DAYS=${1:-365}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_094: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD094_OUT:-evidence/BD-094}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd094.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
SPIKE=spikes/spike_a_l1/Cargo.toml
OPTIMIZED=()
[ "${FORL_SPIKE_OPTIMIZED:-0}" = 1 ] && OPTIMIZED=(--optimized)

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
{
  echo "# command: cargo test --release --manifest-path $SPIKE"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --release --locked -j "$FORL_JOB_CORES" --manifest-path "$SPIKE" 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_094.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_094.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_094: step 1: the tests failed or none ran (see $OUT/test_bd_094.txt)" >&2; exit 1; }
cargo build -q --release --locked -j "$FORL_JOB_CORES" --manifest-path "$SPIKE" < /dev/null || exit 1
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
PROGRAM=$TARGET_DIR/release/spike_a_l1
[ -n "${CARGO_TARGET_DIR:-}" ] || PROGRAM=spikes/spike_a_l1/target/release/spike_a_l1
[ -x "$PROGRAM" ] || { echo "bd_094: step 1: there is no $PROGRAM" >&2; exit 1; }
echo "step 1: $ran tests of the spike pass"

python3 -I scripts/e2e/bd_094_spike_a.py "$PROGRAM" "$WORK" "$OUT" "$TRIPLE" "$DAYS" "${OPTIMIZED[@]}"
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-094", "command": "scripts/e2e/bd_094_spike_a.sh %s", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$DAYS" "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
cargo run -q --locked -p xtask -- receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-094 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile release --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml \
  --input spikes/spike_a_l1/Cargo.lock=spikes/spike_a_l1/Cargo.lock \
  --artifact test_bd_094="$OUT/test_bd_094.txt" --artifact perf="$OUT/perf.jsonl" --artifact e2e="$OUT/e2e.jsonl" \
  --artifact refusal="$OUT/refusal.jsonl" --artifact program="$PROGRAM" > /dev/null < /dev/null \
  || { echo "bd_094: the receipt was not written" >&2; exit 2; }
cargo run -q --locked -p xtask -- receipt validate "$OUT/receipt.jsonl" < /dev/null || { echo "bd_094: the receipt is not valid" >&2; exit 2; }
[ "$FAILED" -eq 0 ] && echo "bd_094: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
