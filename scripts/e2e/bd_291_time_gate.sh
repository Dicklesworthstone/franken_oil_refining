#!/usr/bin/env bash
# BD-291 end to end: the gate G-TIME-01 over the calendars that ship.
#
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and registries/calendars.toml loads at M0
#   2  `cargo test -p forl-clock --test bd_291` passes, and every calendar went 300 years to its boundaries and back
#   3  the gate caught every planted boundary: those that are off by one, and those that are shifted on both ways alike
#   4  a third of a second and an instant off the clock refuse 109 (exit 3), and a missing row 506 (exit 5)
#   5  the loader refuses a copy of calendars.toml whose site has a day of 23 hours: 902 registry_load_rejected, exit 5, by forl-registry
#   6  the record of the run is written, for registries/gate_runs.toml
#
# Output: $FORL_BD291_OUT/<host triple>/ (default evidence/BD-291/<triple>/): test_bd_291.txt, gate.jsonl, refusal.jsonl, e2e.jsonl, boundary_table.digest
# and gate_run_ref.json. Exit 0 only if every step holds, otherwise the number of the first one that does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_291: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD291_OUT:-evidence/BD-291}/$TRIPLE
mkdir -p "$OUT" || exit 2
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask < /dev/null || { echo "bd_291: step 1: xtask does not build" >&2; exit 1; }
exec python3 -I -B scripts/e2e/bd_291_time_gate.py "${CARGO_TARGET_DIR:-$PWD/target}" "$OUT" "$TRIPLE" "${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD)}"
