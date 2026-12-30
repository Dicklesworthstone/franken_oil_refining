#!/usr/bin/env bash
# BD-080 end-to-end verification harness (forl-warrant invariants slice, M0).
# Budget-guarded (exit 4 / FORL-REF-919 on timeout). Runs via rch fail-closed shim.
set -euo pipefail

TIMEOUT_SECS="${FORL_E2E_TIMEOUT_SECS:-300}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

run_with_budget() {
    local label="$1"
    shift
    echo "[bd_080] $label"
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

run_with_budget "refusals catalogue freshness" \
    python3 scripts/registry/generate_refusals.py --check

run_with_budget "forl-warrant unit, bd_080 acceptance, and compile_fail doctests" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p forl-warrant

run_with_budget "forl-types bd_031 refusal catalogue round-trip" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo test -j 1 --locked -p forl-types --test bd_031

run_with_budget "clippy -D warnings (forl-warrant, forl-types)" \
    env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary \
    rch exec -- cargo clippy -j 1 --locked -p forl-warrant -p forl-types --all-targets --no-deps -- -D warnings

echo "[bd_080] PASS"
