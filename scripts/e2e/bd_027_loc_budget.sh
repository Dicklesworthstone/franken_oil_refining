#!/usr/bin/env bash
# BD-027 end-to-end verification script: xtask loc, registries/loc_budget.toml, and xtask check-scope (L-9).
# With a folder as its argument it leaves loc.jsonl and check_scope.jsonl there, the evidence of BD-027.
# Declares explicit job budget (§72.2 rule 8); never runs local cargo directly on macOS host (uses rch or built xtask).
set -euo pipefail

export FORL_JOB_CORES="${FORL_JOB_CORES:-1}"
export FORL_JOB_MEM_GB="${FORL_JOB_MEM_GB:-4}"
export FORL_JOB_WALL_MIN="${FORL_JOB_WALL_MIN:-10}"

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
XTASK_BIN="${XTASK_BIN:-}"
OUT="${1:-$(mktemp -d)}"
mkdir -p "$OUT"

run_xtask() {
  if [[ -n "$XTASK_BIN" ]]; then
    "$XTASK_BIN" "$@"
  else
    RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p xtask -- "$@"
  fi
}

echo "=== 1. xtask check-scope (L-9) on live workspace ==="
run_xtask check-scope --root "$ROOT" | tee "$OUT/check_scope.jsonl"

echo "=== 2. xtask loc on live workspace: every crate inside its budget, no bead too large (any finding stops here) ==="
run_xtask loc --root "$ROOT" | tee "$OUT/loc.jsonl"

echo "=== 3. BD-027 full unit/property/liveness suite ==="
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p xtask --test bd_027
