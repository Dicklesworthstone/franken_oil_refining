#!/usr/bin/env bash
# BD-035 end to end: the source catalogue, the rights of its rows and the grants for their use, asked through a program.
# No mocks: the rows are those of registries/sources.toml and registries/archive_snapshots.toml. Only the grants, the terms
# pages and the publication guard's answers are made up, by forl-src's example `rights_cases`, which says so.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919); sources.toml is
#      what its importer writes, and loads with 242 rows and the plan's count for each tier
#   2  every test of forl-src passes, and forl-src reaches neither forl-claim nor forl-public
#   3  each planted question ends with its refusal and that refusal's exit code (508, 509, 513, 514 with 7, 902 with 5)
#   4  each honest question is answered
# Output: $OUT/<host triple>/ (default evidence/BD-035/<triple>/): test_<target>.txt for each test target, e2e.jsonl,
# refusal.jsonl, receipt.jsonl and digests.txt. Exit 0 only if every step holds, otherwise the number of the first one that
# does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_035_rights: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD035_OUT:-evidence/BD-035}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd035.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }

python3 -I scripts/registry/import_sources.py --check < /dev/null || { echo "bd_035_rights: step 1: sources.toml is not what its importer writes" >&2; exit 1; }

TARGETS=(bd_035 bd_035_archive bd_035_catalogue bd_035_schedule bd_035_vintage)
ARTIFACTS=()
for target in "${TARGETS[@]}"; do
  {
    echo "# command: cargo test -p forl-src --test $target"
    echo "# revision: $REVISION; host: $TRIPLE"
    cargo test --locked -j "$FORL_JOB_CORES" -p forl-src --test "$target" 2>&1 < /dev/null
  } | scrub > "$OUT/test_$target.txt"
  code=${PIPESTATUS[0]}
  ran=$(grep -E '^test result: ok\.' "$OUT/test_$target.txt" | awk '{s += $4} END {print s + 0}')
  [ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_035_rights: step 2: $target failed or ran nothing (see $OUT/test_$target.txt)" >&2; exit 2; }
  echo "step 2: $ran tests of $target pass"
  ARTIFACTS+=(--artifact "test_$target=$OUT/test_$target.txt")
done
cargo tree --locked -p forl-src -e normal > "$WORK/tree.txt" < /dev/null || exit 2
if grep -E 'forl-claim|forl-public' "$WORK/tree.txt"; then
  echo "bd_035_rights: step 2: forl-src reaches forl-claim or forl-public" >&2
  exit 2
fi
cargo build -q --locked -j "$FORL_JOB_CORES" -p forl-src --example rights_cases < /dev/null || exit 2
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || exit 2
PROGRAM=$(cargo build -q --locked -p forl-src --example rights_cases --message-format json < /dev/null | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == "rights_cases": print(m["executable"])')
[ -x "$PROGRAM" ] || { echo "bd_035_rights: step 2: the program was not built" >&2; exit 2; }

python3 -I scripts/e2e/bd_035_rights.py "$PROGRAM" "$OUT" "$TRIPLE"
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-035", "command": "scripts/e2e/bd_035_rights.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
cargo run -q --locked -p xtask -- receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-035 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml \
  --input sources=registries/sources.toml --input archive=registries/archive_snapshots.toml "${ARTIFACTS[@]}" \
  --artifact e2e="$OUT/e2e.jsonl" --artifact refusal="$OUT/refusal.jsonl" --artifact program="$PROGRAM" > /dev/null < /dev/null \
  || { echo "bd_035_rights: the receipt was not written" >&2; exit 2; }
# shellcheck disable=SC2046
cargo run -q --locked -p xtask -- digest $(printf "$OUT/test_%s.txt " "${TARGETS[@]}") "$OUT"/{e2e.jsonl,refusal.jsonl,receipt.jsonl} \
  registries/sources.toml registries/archive_snapshots.toml Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_035_rights: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
