#!/usr/bin/env bash
# BD-055 end to end: whose oil is in a tank, to the last femtogram. The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_055_origin_vec.sh [OUT]. OUT is evidence/BD-055 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-055 bd_055_origin_vec "${1:-evidence/BD-055}" <<'TABLE'
forl-stream bd_055 reproducible_permutations_match_independent_mass_sums any_grouping_of_the_same_inflows_gives_the_same_bytes exact_threshold_and_full_mass_range all_simultaneous_contributions_count_before_retention a_pairwise_merger_of_eight_loses_what_the_n_ary_rule_keeps nine_equal_shares_are_all_retained check_history_when_an_origin_might_reenter a_history_that_could_not_have_been_is_refused
forl-balance bd_055_origin_split entries_and_residual_add_up_to_the_mass_after_every_split residual_concentration_requires_history_before_publishing_daughters
TABLE
