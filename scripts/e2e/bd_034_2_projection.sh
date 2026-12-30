#!/usr/bin/env bash
# BD-034.2 end to end: one log and its projections on a real disk, each command a process of its own. No mocks: the
# program is forl-store's example `projection_db`, and Python's SQLite reads, and once damages, the same database files.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN, FORL_JOB_DISK_MB; absent: exit 2,
#      919), the scratch folder has that much room, and the program and its test target are built and run
#   2  10,000 records are written and published into the database; a second opening uses the file as it is, and SQLite
#      finds it whole and counts the same records
#   3  a second database, written from the log alone and stopped once by its budget, has the live digest; one field
#      changed by hand is named by table and key (exit 8), and the next opening writes the database again
#   4  the in-memory index answers every question of the set as the database does
#   5  the log replayed to three places, by sequence and by recorded instant, has the two digests that
#      tests/fixtures/bd_034_2/as_of.json gives for each, whatever the host
#   6  a freeze under the live rulings refuses 304 `freeze_without_ruling`, exit 7; after a fixture ruling a new layout
#      refuses 502 `schema_change_without_migration`, exit 6, and is admitted with a migration record
#   7  eight publishers killed with SIGKILL: each time the file holds all that was said to be published, and is used
#   8  under a key the content is the same, no body and no key stands in any file, and SQLite cannot read it
# Output: $OUT/<host triple>/ (default evidence/BD-034.2/<triple>/): test_bd_034_2.txt, e2e.jsonl, refusal.jsonl,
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
[ -n "$TRIPLE" ] || { echo "bd_034_2: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD0342_OUT:-evidence/BD-034.2}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd0342.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
free=$(df -Pk "$WORK" | awk 'NR==2 {print int($4 / 1024)}')
[ "$free" -ge "$FORL_JOB_DISK_MB" ] || { echo "bd_034_2: step 1: $free MB free, $FORL_JOB_DISK_MB declared" >&2; exit 1; }

STORE=(--locked -j "$FORL_JOB_CORES" -p forl-store --features fsqlite)
TESTS=(--test bd_034_2_registry --test bd_034_2_vintage --test bd_034_2_migration --test bd_034_2_projection --test bd_034_checkpoint)
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
# `xtask lint close-reasons` takes a record whose first line names one target and no feature, so the plain run comes first.
tested() {
  echo "# command: cargo test -p forl-store $*"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-store "$@" 2>&1 < /dev/null
}
{ tested --test bd_034_2_projection && tested --features fsqlite "${TESTS[@]}"; } | scrub > "$OUT/test_bd_034_2.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_034_2.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_034_2: step 1: the test targets failed or ran nothing (see $OUT/test_bd_034_2.txt)" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 1
PROGRAM=$(cargo build -q "${STORE[@]}" --example projection_db --message-format json < /dev/null \
  | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == "projection_db": print(m["executable"])')
[ -x "$PROGRAM" ] || { echo "bd_034_2: step 1: the program was not built" >&2; exit 1; }
echo "step 1: $ran tests pass; $free MB free"

python3 -I -B scripts/e2e/bd_034_2_projection.py "$PROGRAM" "$WORK" "$OUT" registries tests/fixtures/bd_034_2/as_of.json
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-034.2", "command": "scripts/e2e/bd_034_2_projection.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s, "disk_mb": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" "$FORL_JOB_DISK_MB" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
cargo run -q --locked -p xtask -- receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-034.2 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml --input as_of=tests/fixtures/bd_034_2/as_of.json \
  --artifact test_bd_034_2="$OUT/test_bd_034_2.txt" --artifact e2e="$OUT/e2e.jsonl" \
  --artifact refusal="$OUT/refusal.jsonl" --artifact program="$PROGRAM" > /dev/null < /dev/null \
  || { echo "bd_034_2: the receipt was not written" >&2; exit 2; }
cargo run -q --locked -p xtask -- digest "$OUT"/{test_bd_034_2.txt,e2e.jsonl,refusal.jsonl,receipt.jsonl} Cargo.lock \
  < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_034_2: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
