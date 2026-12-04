#!/usr/bin/env bash
# BD-053 E2E verification harness for FORL-qualified non-formula C4+ isomer IDs
# and the R-ST-6 byte-equality collision guard (FE-07; §54.1-§54.2).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$REPO_ROOT"

# Step 1: Enforce declared job budget (FORL-REF-919, exit 2 if undeclared).
if [[ "${BD053_CHECK_BUDGET_REFUSAL:-0}" == "1" ]]; then
  if [[ -z "${FORL_JOB_CORES:-}" || -z "${FORL_JOB_MEM_MIB:-}" || -z "${FORL_JOB_WALL_SEC:-}" ]]; then
    echo '{"code":"FORL-REF-919","key":"job_budget_undeclared","exit":2,"detail":"declare FORL_JOB_CORES, FORL_JOB_MEM_MIB, FORL_JOB_WALL_SEC"}' >&2
    exit 2
  fi
fi

export FORL_JOB_CORES="${FORL_JOB_CORES:-1}"
export FORL_JOB_MEM_MIB="${FORL_JOB_MEM_MIB:-512}"
export FORL_JOB_WALL_SEC="${FORL_JOB_WALL_SEC:-300}"

# Verify undeclared budget refusal arm (919, exit 2) in a clean subshell.
set +e
env -u FORL_JOB_CORES -u FORL_JOB_MEM_MIB -u FORL_JOB_WALL_SEC \
  BD053_CHECK_BUDGET_REFUSAL=1 bash "$0" >/dev/null 2>&1
budget_rc=$?
set -e
if [[ "$budget_rc" -ne 2 ]]; then
  echo "FAIL: budget-less run exited $budget_rc, expected 2 (FORL-REF-919)" >&2
  exit 1
fi

# Step 2: Refusal catalogue freshness check (911/914/916 registered & generated).
python3 scripts/registry/generate_refusals.py --check

# Step 3: Remote fail-closed rch execution of `cargo test -j 1 --locked -p forl-basis --test bd_053`.
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- \
  cargo test -j 1 --locked -p forl-basis --test bd_053

# Step 4: Verify all pinned BD-053 fixture files exist and are non-empty.
for f in \
  tests/fixtures/bd_053/fs_ids.txt \
  tests/fixtures/bd_053/honest/isolated_fixture_catalogue.tsv \
  tests/fixtures/bd_053/planted/colliding_catalogue.tsv \
  tests/fixtures/bd_053/planted/shared_store_mint.tsv; do
  [[ -s "$f" ]] || { echo "FAIL: missing or empty fixture $f" >&2; exit 5; }
done

echo "bd_053_isomer_ids.sh: PASS (budget guard 919 verified; refusal catalogue fresh; cargo test -p forl-basis --test bd_053 green)"
