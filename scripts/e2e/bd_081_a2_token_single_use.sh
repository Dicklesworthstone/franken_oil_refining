#!/usr/bin/env bash
# BD-081 end-to-end verification harness (A2 single-use tokens, gym type separation, K-side AuthorizeAndReserve).
# Budget-guarded (exit 4 / FORL-REF-919 on timeout). Runs via rch fail-closed shim.
set -euo pipefail

TIMEOUT_SECS="${FORL_E2E_TIMEOUT_SECS:-300}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

run_with_budget() {
    local label="$1"
    shift
    echo "[bd_081] $label"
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

run_with_budget "forl-warrant bd_081 acceptance & 10k property tests" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p forl-warrant --test bd_081

run_with_budget "forl-warrant compile_fail & positive companion doctests" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p forl-warrant --doc

echo "[bd_081] PASS"
