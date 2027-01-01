#!/usr/bin/env bash
# BD-158.2 end to end (INV-WAR-17): a planted defect ends in its inert sink, and no copy of it is released, whatever it is called and whoever signed it (401).
# An ordinary effect of the same queue goes out as before.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_158_2_probe_guard.sh [OUT]. OUT is evidence/BD-158.2 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-158.2 bd_158_2_probe_guard "${1:-evidence/BD-158.2}" <<'TABLE'
forl-warrant/full bd_158_2 inv_war_17_probe_no_conversion ordinary_effect_same_queue_passes approved_probe_inert_sink_only probe_registry_load_rejects_duplicate_digest the_guard_knows_exactly_what_is_registered a_name_of_probes_does_not_leave without_the_register_nothing_leaves a_probe_registered_after_the_check_is_caught only_a_registered_and_signed_body_is_a_probe
TABLE
