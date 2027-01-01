#!/usr/bin/env bash
# BD-054 end to end: what a stream holds is exact, and what it knows of its cuts goes with them. The tests that carry the bead's criteria pass, each
# by its name, and forl-balance shares a thousand random streams out to the same bytes on every machine.
#
# Usage: scripts/e2e/bd_054_stream_state.sh [OUT]. OUT is evidence/BD-054 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-054 bd_054_stream_state "${1:-evidence/BD-054}" <<'TABLE'
forl-stream bd_054 salt_hydrolysis_and_signed_water_carry_close_at_nmol_grain every_trace_account_holds_the_atoms_of_its_formula the_worked_acid_number_needs_its_oxygen what_nobody_said_of_a_cut_stays_unknown no_mass_is_stored
forl-stream --doc inventory::StreamInventory
forl-balance bd_054_structure a_split_takes_the_elements_along_with_their_structure an_acid_stays_whole a_share_can_be_a_volume_alone shares_of_a_stream_are_the_stream
forl-balance bd_054_transfers a_full_material_split_and_remix_recover_every_account
forl-balance bd_056 hydrolysis_settles_water_carry_on_the_second_step_and_neutralization_closes
forl-balance bd_056_molecules swapping_isomers_closes_atoms_but_requires_the_matching_admitted_extent two_nanomoles_of_hydrogen_weigh_the_same_whole_and_split
forl-balance bd_057_attributed_reactions the_worked_desulfurization_closes_to_the_last_femtogram
forl-qty bd_043_3 the_hydrogen_ledger_runs_thirty_years_and_a_64_bit_one_does_not
forl-unitops bd_054_structure the_crude_unit_hands_on_what_is_known_of_its_cuts the_column_hands_it_on_too
TABLE
