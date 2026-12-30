#!/usr/bin/env bash
# BD-034 end to end: the assembled store on a real disk. One child's program writes the log and its blobs, the other's
# projects it into the database, each command a process of its own. No mocks: the damage is done to the files.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN, FORL_JOB_DISK_MB; absent: exit 2,
#      919), both children's scripts end with 0, and the tests of `bd_034` pass
#   2  one store of 10,000 records, a quarter of them in the blobs: its head, MMR root and projection digest
#   3  one bit of a record: 505, exit 8, from the log and from its projection alike; a blob taken away: 506, exit 5; an
#      append on a head that has moved: 502, exit 6
#   4  the database written again from the log alone has the live digest, also after a torn tail
# Output: $OUT/<host triple>/ (default evidence/BD-034/<triple>/): test_bd_034.txt, e2e.jsonl, refusal.jsonl,
# receipt.jsonl and digests.txt, which also names the children's digests. The children write to their own evidence
# folders. FORL_SCRATCH names an existing folder on the disk to be tried (default: TMPDIR).
# Exit 0 only if every step holds, otherwise the number of the first one that does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN FORL_JOB_DISK_MB; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_034: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD034_OUT:-evidence/BD-034}/$TRIPLE
LOG=${FORL_BD0341_OUT:-evidence/BD-034.1}/$TRIPLE
SQL=${FORL_BD0342_OUT:-evidence/BD-034.2}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd034.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT

bash scripts/e2e/bd_034_1_log_core.sh || { echo "bd_034: step 1: bd_034_1_log_core.sh ended with $?" >&2; exit 1; }
bash scripts/e2e/bd_034_2_projection.sh || { echo "bd_034: step 1: bd_034_2_projection.sh ended with $?" >&2; exit 1; }

STORE=(--locked -j "$FORL_JOB_CORES" -p forl-store --features fsqlite)
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
# `xtask lint close-reasons` takes a record whose first line names one target and no feature, so the plain run comes first.
tested() {
  echo "# command: cargo test -p forl-store $*"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-store "$@" 2>&1 < /dev/null
}
{ tested --test bd_034 && tested --features fsqlite --test bd_034; } | scrub > "$OUT/test_bd_034.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_034.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_034: step 1: the test target failed or ran nothing (see $OUT/test_bd_034.txt)" >&2; exit 1; }
program() {
  cargo build -q "${STORE[@]}" --example "$1" --message-format json < /dev/null | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == sys.argv[1]: print(m["executable"])' "$1"
}
LOG_CORE=$(program log_core)
DATABASE=$(program projection_db)
[ -x "$LOG_CORE" ] && [ -x "$DATABASE" ] || { echo "bd_034: step 1: a program was not built" >&2; exit 1; }
echo "step 1: both children's scripts hold, $ran tests of bd_034 pass"

python3 -I -B scripts/e2e/bd_034_store.py "$LOG_CORE" "$DATABASE" "$WORK" "$OUT"
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-034", "command": "scripts/e2e/bd_034_store.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s, "disk_mb": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" "$FORL_JOB_DISK_MB" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
cargo run -q --locked -p xtask -- receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-034 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml \
  --input bd_034_1="$LOG/digests.txt" --input bd_034_2="$SQL/digests.txt" \
  --artifact test_bd_034="$OUT/test_bd_034.txt" --artifact e2e="$OUT/e2e.jsonl" \
  --artifact refusal="$OUT/refusal.jsonl" --artifact log_core="$LOG_CORE" --artifact projection_db="$DATABASE" \
  > /dev/null < /dev/null || { echo "bd_034: the receipt was not written" >&2; exit 2; }
cargo run -q --locked -p xtask -- digest "$OUT"/{test_bd_034.txt,e2e.jsonl,refusal.jsonl,receipt.jsonl} \
  "$LOG/digests.txt" "$SQL/digests.txt" Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_034: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
