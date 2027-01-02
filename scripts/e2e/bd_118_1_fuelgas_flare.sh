#!/usr/bin/env bash
# BD-118.1 end to end: the fuel gas of a refinery is mixed, natural gas fills what is missing, what is left over goes to the flare, and the flare is held
# against the rule for refineries (40 CFR 63.670). First on invented cards, then on a flare that was measured, then in the twin when a sulfur train stops.
# The tests that carry the criteria pass, each by its name, wherever they stand.
#
# Usage: scripts/e2e/bd_118_1_fuelgas_flare.sh [OUT]. OUT is evidence/BD-118.1 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-118.1 bd_118_1_fuelgas_flare "${1:-evidence/BD-118.1}" <<'TABLE'
forl-unitops fuel_gas mixed_molecular_heating_value_is_an_exact_supplied_molar_sum a_primary_deficit_draws_only_available_makeup_and_returns_the_remainder primary_fuel_serves_demand_before_makeup_and_surplus_remains_real_material heating_convention_reference_and_negative_demand_refuse_before_dispatch
forl-unitops worked_sulfur_and_flare_days a_hundred_parts_per_million_of_hydrogen_sulfide_make_151_kilograms_a_day a_flare_at_98_percent_leaves_its_carbon_dioxide_and_its_methane ten_thousand_releases_keep_their_atoms
forl-unitops combustion flare_eighty_ten_ten_mix_keeps_unburned_carbon_at_ninety_eight_percent partial_sulfur_conversion_keeps_h2s_and_counts_preexisting_so2_once
forl-balance bd_057_reactions combustion_changes_species_and_preserves_each_element bad_formula_or_unbalanced_card_is_refused_on_load
forl-flowsheet network_fuel_utilities default_psa_header_heater_and_flare_match_independent_known_answers disappearing_primary_and_bounded_makeup_change_actual_process_heat unused_primary_and_explicit_relief_reach_real_flare_products
forl-unitops bd_118_1 flare_nhv_cz_15_minute_block flare_nhv_dil_applicable_case flare_pilot_loss flare_visible_emissions_case a_richer_gas_may_leave_faster what_is_missing_is_unknown each_limit_is_a_passport_of_the_flare the_rule_parts_the_runs_of_a_real_flare
forl-rulebook bd_118_1_flares a_flare_keeps_the_rule_from_january_2019_on the_heating_values_are_heats_of_combustion_but_for_hydrogen
forl-archetype less_crude the_flare_needs_natural_gas_for_the_acid_gas
TABLE
