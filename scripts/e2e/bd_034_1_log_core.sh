#!/usr/bin/env bash
# BD-034.1 end to end: forl-store's journal and blob store on a real disk, written, damaged, killed and copied by
# separate processes. No mocks: the program is forl-store's example `log_core`, the damage is done to its files.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN, FORL_JOB_DISK_MB; absent: exit 2,
#      919), the scratch folder has that much room, and the program and its test target are built and run. The writer is a
#      job itself: without a budget it is refused with 919, and a commit that its disk quota does not hold with 903
#   2  1,000 records in three segments, a quarter of them in the blob store: every acknowledgement in order, and the reopened journal has
#      the acknowledged head and every body. The same records in one segment have the same head and MMR root
#   3  one bit of the log: 505 `mid_log_corruption`, exit 8, and the damaged file is left as it was; one bit of a blob:
#      505, exit 8; a blob taken away: 506, exit 5; both name the blob. A segment cut short or changed in its header: 505
#      `mid_log_corruption`; a segment taken away: 506
#   4  a cut tail: the journal opens, one recovery event stands in it, and a second opening adds none
#   5  an append on a head that has moved: 502, exit 6, and nothing is appended
#   6  a backup and what is restored from it have the head, the MMR root and every body of the original; a backup read
#      against another head refuses 502, one that lacks a blob 506
#   7  eight writers killed with SIGKILL, one after the other in one journal: every record whose acknowledgement got out
#      is there with its digest; a sweep then removes the files of interrupted puts, records that, and takes no blob
# Output: $OUT/<host triple>/ (default evidence/BD-034.1/<triple>/): test_bd_034_1.txt, e2e.jsonl, refusal.jsonl,
# receipt.jsonl and digests.txt. FORL_SCRATCH names an existing folder on the disk to be tried (default: TMPDIR).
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
[ -n "$TRIPLE" ] || { echo "bd_034_1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD0341_OUT:-evidence/BD-034.1}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd0341.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
free=$(df -Pk "$WORK" | awk 'NR==2 {print int($4 / 1024)}')
[ "$free" -ge "$FORL_JOB_DISK_MB" ] || { echo "bd_034_1: step 1: $free MB free, $FORL_JOB_DISK_MB declared" >&2; exit 1; }

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
{
  echo "# command: cargo test -p forl-store --test bd_034_1"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-store --test bd_034_1 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_034_1.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_034_1.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_034_1: step 1: the test target failed or ran nothing (see $OUT/test_bd_034_1.txt)" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p forl-store --example log_core < /dev/null || exit 1
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
executable() { python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == sys.argv[1]: print(m["executable"])' "$1"; }
PROGRAM=$(cargo build -q --locked -p forl-store --example log_core --message-format json < /dev/null | executable log_core)
TESTS=$(cargo test -q --locked -p forl-store --test bd_034_1 --no-run --message-format json < /dev/null | executable bd_034_1)
[ -x "$PROGRAM" ] && [ -x "$TESTS" ] || { echo "bd_034_1: step 1: the program or its tests were not built" >&2; exit 1; }
echo "step 1: $ran tests of bd_034_1 pass; $free MB free"

python3 -I scripts/e2e/bd_034_1_log_core.py "$PROGRAM" "$WORK" "$OUT" "$TRIPLE"
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-034.1", "command": "scripts/e2e/bd_034_1_log_core.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s, "disk_mb": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" "$FORL_JOB_DISK_MB" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
cargo run -q --locked -p xtask -- receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-034.1 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml \
  --artifact test_bd_034_1="$OUT/test_bd_034_1.txt" --artifact e2e="$OUT/e2e.jsonl" \
  --artifact refusal="$OUT/refusal.jsonl" --artifact program="$PROGRAM" > /dev/null < /dev/null \
  || { echo "bd_034_1: the receipt was not written" >&2; exit 2; }
# The journal of step 2 follows from its records alone, so its head and its MMR root are the same on every host.
{
  cargo run -q --locked -p xtask -- digest "$OUT"/{test_bd_034_1.txt,e2e.jsonl,refusal.jsonl,receipt.jsonl} Cargo.lock \
    "$TESTS" < /dev/null &&
    python3 -I -c 'import json,sys
rows = [json.loads(line) for line in open(sys.argv[1])]
output = next((row.get("output", {}) for row in rows if row["step"] == 2), {})
for name in ("head", "mmr_root"): print(output.get(name), "", name, "after step 2")' "$OUT/e2e.jsonl"
} | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_034_1: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
