#!/usr/bin/env bash
# BD-158.1 end to end (§44.4, INV-WAR-13): the moves of a season pass the same 16 steps as the effects at the real site. An intent of one universe is
# refused in the other (309, exit 7), no move touches a safety system (401 `gym_sis_move`, exit 7), and none goes against a stop-work (411, exit 7).
# The tests that carry the bead's criteria pass, each by its name. That the clocks and the receipts do not mix is among the doc tests.
#
# Usage: scripts/e2e/bd_158_1_gym_lane.sh [OUT]. OUT is evidence/BD-158.1 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-158.1 bd_158_1_gym_lane "${1:-evidence/BD-158.1}" <<'TABLE'
forl-warrant/full bd_158_1 a_move_within_the_mandate_passes_every_step gym_intent_real_path_309 real_intent_gym_path_309 gym_lane_full_order a_class_that_needs_a_witness_needs_it_in_a_season_too dc_sis_no_agent_verb_gym dc_reg_gym_only never_delegable_act_env_principal_only a_prepared_move_needs_the_environments_release acting_alone_needs_what_a_grant_would_have a_covered_change_needs_the_environments_board a_probe_passes_in_no_lane stop_work_gym_411 inv_war_13_gym_lint_countermand inv_war_13_property_stop_work_and_shutdown no_intent_of_a_season_passes_at_the_real_site full_feature_deps_unchanged
forl-warrant/full --doc
TABLE
