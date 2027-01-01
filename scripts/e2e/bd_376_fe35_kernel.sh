#!/usr/bin/env bash
# BD-376 end to end: layout, reactions, extents, realizability and splits together. The tests that carry the bead's criteria pass, each by its name.
# OUT/<triple>/e2e.jsonl has a line for every planted defect of G-SP-01's FE-35 arm with what became of it and of its honest twin, for BD-058 and BD-152.
#
# Usage: scripts/e2e/bd_376_fe35_kernel.sh [OUT]. OUT is evidence/BD-376 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-376 bd_376_fe35_kernel "${1:-evidence/BD-376}" <<'TABLE'
forl-balance bd_376 the_known_answers_close_through_the_audit_of_a_step two_to_the_54_less_one_is_split_exactly_in_a_stream every_planted_defect_is_refused_and_its_honest_twin_passes random_cards_extents_and_splits_leave_no_residual_and_one_unit_is_found
forl-basis bd_376_1
forl-balance bd_376_2
forl-balance bd_376_3
forl-stream bd_052_census the_acceptance_stream_closes_and_its_lumps_stay_lumps only_the_ester_brings_oxygen
forl-balance bd_057_reactions combustion_and_reforming_have_the_same_atoms_on_both_sides bad_formula_or_unbalanced_card_is_refused_on_load
forl-balance bd_376_apportionment a_float_quota_makes_a_unit_at_two_to_the_54_and_the_integer_rule_does_not
TABLE
