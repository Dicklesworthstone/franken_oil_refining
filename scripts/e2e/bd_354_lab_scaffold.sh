#!/usr/bin/env bash
# BD-354 end to end: the workspace's layers hold, and a planted edge from forl-contract to forl-lab, or from forl-lab to an engine or a validator, is found.
# The table of test methods loads, and a row without its edition or its domain does not. A method without a row stays Pending (506), an index never meets a
# specification on the engine (113), and a sample that the method is not for gets a reason and no number.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_354_lab_scaffold.sh [OUT]. OUT is evidence/BD-354 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-354 bd_354_lab_scaffold "${1:-evidence/BD-354}" <<'TABLE'
xtask bd_023 honest_current_graph every_case_has_a_test contract_to_lab_planted lab_to_e_and_v_planted
forl-claim bd_354_method_types a_method_has_an_edition_of_its_own_standard_and_reports_one_quantity a_number_comes_out_only_under_its_own_key only_equal_keys_compare an_estimate_is_never_an_observation_and_a_measurement_never_a_forecast a_claim_that_was_sent_is_asked_the_same a_result_has_one_spelling_and_no_byte_of_it_is_idle a_number_is_finite_and_a_missing_one_has_a_reason
forl-claim --doc
forl-lab bd_354 the_table_and_the_types_know_the_same_methods a_row_without_its_edition_its_domain_or_its_limits_does_not_load a_second_edition_is_a_second_row_and_every_word_of_a_row_counts a_method_without_a_row_or_a_model_stays_pending an_index_never_meets_a_specification_on_the_engine a_prediction_is_a_forecast_by_a_model_and_names_its_card_and_row a_sample_that_the_method_is_not_for_gets_a_reason_and_no_number nothing_beyond_a_limit_is_moved_inside a_model_says_where_its_sample_lies_on_every_limit outside_its_card_a_model_says_nothing a_model_comes_in_once_and_with_a_range_for_each_input a_row_says_only_what_a_sample_can_say_of_itself a_measurement_is_no_prediction a_prediction_counts_only_if_it_was_sealed_before_its_result
TABLE
