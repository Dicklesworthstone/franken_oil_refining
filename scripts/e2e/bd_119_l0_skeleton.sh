#!/usr/bin/env bash
# BD-119 end to end, as far as it goes: units told by a vector of yields, whose atoms close. A hydrocracker, a deasphalter, an extraction of
# lubricating oil and an alkylation stand on printed runs. Every other unit of level 0 is still to come, and with it the bead's other criteria.
# The tests that carry the criteria pass, each by its name, wherever they stand.
#
# Usage: scripts/e2e/bd_119_l0_skeleton.sh [OUT]. OUT is evidence/BD-119 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-119 bd_119_l0_skeleton "${1:-evidence/BD-119}" <<'TABLE'
forl-flowsheet bd_119_yields o_10_comes_out_exactly a_slope_counts_from_the_oil_that_was_measured an_oil_becomes_what_its_vector_says_and_takes_up_what_the_atoms_miss without_a_stream_of_hydrogen_the_oils_share_what_there_is a_unit_may_give_hydrogen_off two_thousand_vectors_lose_no_atom what_the_vector_was_not_measured_with_is_refused a_card_that_contradicts_itself_is_none every_number_of_a_vector_is_in_its_card
forl-archetype bd_119 the_vector_is_what_the_plant_made the_atoms_foretell_the_hydrogen the_law_of_hydrogen_holds_for_what_is_no_sulfur no_atom_and_no_joule_of_the_hydrocracker_is_lost another_oil_is_refused ten_partings_close_and_keep_their_sulfur one_split_foretells_the_sulfur_of_other_oils where_the_metals_go_was_not_printed each_card_has_its_unit
forl-archetype bd_119_alkylation the_printed_balance_closes one_isobutane_for_each_olefin_foretells_the_isobutane_and_the_alkylate a_pilot_plant_lies_around_both_numbers the_plans_vector_counts_volumes no_atom_and_no_joule_is_lost the_printed_feed_alone_falls_short without_isobutane_nothing_is_made the_card_says_what_it_rests_on
forl-thermo-bridge records the_records_are_nasas
forl-archetype limits every_unit_of_a_kind_runs_on_a_card_of_the_table
forl-archetype unit_cards every_case_and_source_of_a_row_stands_in_the_plants_files
forl-unitops l0_conversion delta_base_o10_arithmetic_and_operating_modes_drive_different_real_conversion domain_modes_and_control_names_never_silently_extrapolate a_non_l0_source_identity_cannot_be_silently_relabeled
TABLE
