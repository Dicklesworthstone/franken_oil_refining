#!/usr/bin/env bash
# BD-158.4 end to end (§44.3, §44.11, INV-WAR-20): each check, at the real site and in a season, leaves one whole record in the checker's log before
# there is an answer, and its caller sees only what it may inspect. Worlds that differ in nothing but hidden records give one answer, byte for byte
# and at the same moment; what is hidden is one 301 `diagnostic_visibility_denied` (exit 7). The tests that carry the bead's criteria pass, each by
# its name. That a caller cannot get at the record is among the doc tests, and that nobody asks past the log is xtask's.
#
# Usage: scripts/e2e/bd_158_4_caller_projection.sh [OUT]. OUT is evidence/BD-158.4 if nothing is said. For budget, exit codes and files see
# named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-158.4 bd_158_4_caller_projection "${1:-evidence/BD-158.4}" <<'TABLE'
forl-warrant/full bd_158_4 each_check_leaves_one_receipt_with_every_failing_step a_receipt_names_the_request_and_its_inputs inv_war_20_twin_worlds_give_one_answer each_step_rests_on_what_the_table_says each_caller_sees_the_steps_of_its_scope what_is_hidden_is_one_refusal_with_fixed_words no_answer_leaves_without_its_record_or_off_the_beat every_row_names_code_subcase_exit_fix_and_raiser the_look_before_the_check_writes_to_the_same_log a_damaged_receipt_is_none
forl-warrant/full --doc
xtask bd_158_4_callers no_shipped_code_asks_the_checker_past_the_log a_planted_call_is_seen_and_a_request_is_not
TABLE
