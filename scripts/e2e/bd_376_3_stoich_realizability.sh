#!/usr/bin/env bash
# BD-376.3 end to end: a reaction card is admitted only if its atoms balance, an extent takes no species below nothing, and a lump becomes molecules only
# with a proof. The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_376_3_stoich_realizability.sh [OUT]. OUT is evidence/BD-376.3 if nothing is said. For budget, exit codes and files see
# named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-376.3 bd_376_3_stoich_realizability "${1:-evidence/BD-376.3}" <<'TABLE'
forl-balance bd_376_3 a_lump_with_a_composition_becomes_its_molecules a_lump_without_a_composition_is_refused_and_keeps_its_atoms what_is_no_proof_or_no_mixture_writes_nothing an_extent_beyond_the_feed_is_refused_with_exit_3
forl-balance bd_376_realizability a_bound_of_four_ethanes_excludes_the_only_mixture realizability_requires_nonnegative_integral_species_and_exact_atom_totals a_proof_against_a_mixture_that_exists_is_refused a_negative_weight_on_a_bound_proves_nothing solver_reconstructs_large_hydrocarbons_and_generates_checkable_exclusions
forl-balance bd_057_reactions combustion_and_reforming_have_the_same_atoms_on_both_sides combustion_changes_species_and_preserves_each_element coupled_reforming_and_shift_check_the_joint_result bad_formula_or_unbalanced_card_is_refused_on_load
TABLE
