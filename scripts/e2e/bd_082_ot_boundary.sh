#!/usr/bin/env bash
# BD-082 end-to-end verification harness (OT boundary 401, MOC 402, INV-WAR-5 check-deps).
# Budget-guarded (exit 4 / FORL-REF-919 on timeout). Runs via rch fail-closed shim.
set -euo pipefail

TIMEOUT_SECS="${FORL_E2E_TIMEOUT_SECS:-300}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

run_with_budget() {
    local label="$1"
    shift
    echo "[bd_082] $label"
    if command -v timeout >/dev/null 2>&1; then
        local rc=0
        timeout "${TIMEOUT_SECS}s" "$@" || rc=$?
        if [ "$rc" -ne 0 ]; then
            if [ "$rc" -eq 124 ]; then
                echo "FORL-REF-919 budget_exceeded: $label exceeded ${TIMEOUT_SECS}s" >&2
                exit 4
            fi
            exit "$rc"
        fi
    else
        "$@"
    fi
}

run_with_budget "forl-warrant bd_082 OT boundary & MOC 10k property suite" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p forl-warrant --test bd_082

run_with_budget "xtask bd_025 INV-WAR-5 OT write-client ban suite" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p xtask --test bd_025

echo "[bd_082] PASS"
