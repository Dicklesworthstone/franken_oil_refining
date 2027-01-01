#!/usr/bin/env bash
# BD-148 end to end: each of the six kinds of hazard law weighs a path as a second program does, 4,000 drawn paths for each have a mean weight of 1, two tilted
# families are refused (715), and below a fifth of effective sample nothing is said of natural frequency.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_148_scenario_is.sh [OUT]. OUT is evidence/BD-148 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-148 bd_148_scenario_is "${1:-evidence/BD-148}" <<'TABLE'
forl-scenario bd_148 known_answer_five_year first_failure_0_25yr six_law_reference ess_ex_ante normalization bernoulli_substitution_mutant two_family_tilt_refused a_tilt_covers_the_natural_law_and_leaves_the_agent_out what_is_no_path_of_a_law a_stressed_set_finds_the_natural_frequency below_a_fifth_only_the_stressed_law_speaks no_weight_is_capped either_effective_size_is_enough_to_withhold a_sample_that_missed_the_failures_is_no_estimate never_pooled arm_specific_default arm_specific_unequal_histories_admitted_shared_weight_refused a_process_that_no_arm_moves_has_one_weight seed_tree_design_keyed a_set_is_named_by_what_it_draws weighing_is_paid_from_a_declared_budget
TABLE
