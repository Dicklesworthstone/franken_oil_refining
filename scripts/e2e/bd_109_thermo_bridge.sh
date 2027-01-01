#!/usr/bin/env bash
# BD-109 end to end: flashes from sourced rows against a second equation of state, every refusal with its code and exit, and a recorded replay.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_109_thermo_bridge.sh [OUT]. OUT is evidence/BD-109 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-109 bd_109_thermo_bridge "${1:-evidence/BD-109}" <<'TABLE'
forl-thermo-bridge bd_109 a_split_and_its_heat_are_those_of_a_second_equation a_mixture_is_found_again_by_its_heat a_pure_substance_boils_at_one_temperature_with_any_part_of_it_vapor a_shift_of_the_volume_is_taken_off_once a_heavy_cut_follows_the_law_of_1978_and_nobody_vouches_for_it hydrogen_and_water_are_told_and_a_third_phase_is_refused a_gas_needs_a_measured_coefficient_and_a_hydrocarbon_does_not a_coefficient_that_changes_with_temperature_splits_and_knows_no_heat outside_of_a_row_the_variable_the_model_and_the_range_are_named a_package_counts_heat_from_one_reference a_decision_wants_to_know_how_sure_every_number_is near_a_critical_point_and_out_of_work_there_is_no_answer a_receipt_names_what_it_came_from whole_numbers_part_an_inventory_and_a_replay_asks_no_equation a_hundred_thousand_splits_lose_nothing
forl-thermo-bridge bd_056_energy a_bare_steam_table_enthalpy_is_refused_at_a_formation_port
TABLE
