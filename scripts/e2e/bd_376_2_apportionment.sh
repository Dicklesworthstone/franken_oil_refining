#!/usr/bin/env bash
# BD-376.2 end to end: integers alone share out matter, one crate has the rule, and every split of a lower layer is that rule. The tests that carry the
# bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_376_2_apportionment.sh [OUT]. OUT is evidence/BD-376.2 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-376.2 bd_376_2_apportionment "${1:-evidence/BD-376.2}" <<'TABLE'
forl-balance bd_376_2 a_models_shares_are_rounded_once_and_the_receipt_says_how_far shares_that_are_none_are_refused a_receipt_replays_its_split_from_integers_alone a_stream_is_split_as_the_apportioner_splits_each_column a_stream_is_refined_as_the_apportioner_splits_each_column a_cut_and_a_table_of_cuts_are_split_as_the_apportioner_splits_each_part
forl-balance bd_376_apportionment a_float_quota_makes_a_unit_at_two_to_the_54_and_the_integer_rule_does_not exact_card_known_answers_and_signed_trace_carries the_whole_domain_is_split_as_counting_by_rank_says outside_its_domain_a_split_has_its_registered_subcase_and_exit the_same_flow_in_other_timesteps_conserves_and_drifts_less_than_a_unit_a_step one_ulp_in_a_weight_may_move_units_but_loses_none
forl-balance bd_376_structural multi_category_carbon_restricts_to_original_inventory
forl-balance rc_18_receipts every_field_of_every_receipt_counts
xtask bd_023 sole_impl_planted sole_impl_honest
TABLE
