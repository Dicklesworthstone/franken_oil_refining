#!/usr/bin/env bash
# BD-158.3 end to end (INV-WAR-19): a stop-work among 10,000 other obligations reaches its owner and, at its deadline, the on-call role; while a site has
# too many of them open nothing new starts there (411, exit 7), and its classes fall back. Over the real log no kill loses an item or answers one.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_158_3_obligation_queue.sh [OUT]. OUT is evidence/BD-158.3 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-158.3 bd_158_3_obligation_queue "${1:-evidence/BD-158.3}" <<'TABLE'
forl-warrant/full bd_158_3 inv_war_19_obligation_flood_never_truncated obligation_deadline_escalates obligation_never_ranked ack_required_for_delivered overflow_admits_obligations a_class_is_free_when_no_open_item_names_it an_undeclared_scope_bears_none an_overflow_reaches_what_it_overlaps what_does_not_fit_changes_nothing records_are_the_bytes_that_another_program_writes a_damaged_record_is_none no_item_is_lost_and_no_late_one_is_silent
forl-vv/vv-m1 bd_158_3_store store_round_trip_crash_before_ack an_admission_that_was_killed_can_be_made_again ack_after_log_fsync_only delivery_vs_ack_states overflow_fallback_transition what_the_host_was_told_is_there_after_every_kill warrant_has_no_store_edge gym_has_no_store_edge
forl-warrant/full --doc
TABLE
