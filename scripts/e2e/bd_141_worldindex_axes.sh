#!/usr/bin/env bash
# BD-141 end to end: what the draws of a sealed world are keyed by, and that a seed, a consumer or an arm moves no draw but its own.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_141_worldindex_axes.sh [OUT]. OUT is evidence/BD-141 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-141 bd_141_worldindex_axes "${1:-evidence/BD-141}" <<'TABLE'
forl-types bd_141 there_are_ten_axes_and_one_of_them_has_a_second_name an_axis_has_keys_of_its_own_kind_only a_market_is_drawn_by_the_day_and_a_crude_lot_by_its_name no_two_keys_have_the_same_bytes a_key_has_the_same_bytes_on_every_machine a_repair_begins_a_life_and_the_count_never_begins_again
forl-vv/vv-m1 bd_141_draws a_seed_of_one_axis_moves_the_draws_of_that_axis_alone a_consumer_that_reads_another_axis_is_named a_new_consumer_changes_no_stream_that_is_there a_repair_brings_a_new_draw_and_never_the_other_arms a_sample_has_its_error_in_every_arm a_stream_has_a_design_a_block_and_a_season_and_no_battery a_crate_draws_on_no_axis_but_its_own
forl-clock bd_060 insertion_permutations_give_identical_order_and_state_identity
forl-world decision_admission registered_role_rank_controls_conflicts_not_batch_arrival_or_seat_spelling
TABLE
