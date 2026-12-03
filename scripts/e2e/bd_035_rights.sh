#!/usr/bin/env bash
# BD-035 e2e verification: forl-src rights, catalogue, archive, vintage, and §49.2 schedule tests.
# Runs via rch fail-closed cargo shim on an rch worker or dsr host.
set -euo pipefail

if [[ -z "${FORL_JOB_CORES:-}" || -z "${FORL_JOB_MEM_GB:-}" || -z "${FORL_JOB_WALL_MIN:-}" ]]; then
  echo "bd_035_rights: 919 job_budget_undeclared (set FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN)" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

echo "=== [1/3] sources.toml importer parity check ==="
python3 scripts/registry/import_sources.py --check

echo "=== [2/3] forl-src unit and integration tests ==="
cargo test --locked -j 1 -p forl-src

echo "=== [3/3] S0 closure check (no forl-claim or forl-public in forl-src normal deps) ==="
if cargo tree --locked -p forl-src -e normal | grep -E 'forl-claim|forl-public'; then
  echo "bd_035_rights: S0 closure violation: forl-src reaches forl-claim or forl-public" >&2
  exit 8
fi

echo "bd_035_rights: PASS (cores=${FORL_JOB_CORES} mem_gb=${FORL_JOB_MEM_GB} wall_min=${FORL_JOB_WALL_MIN})"
