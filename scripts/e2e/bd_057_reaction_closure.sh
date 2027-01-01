#!/usr/bin/env bash
# BD-057 end to end: no reaction card is admitted unless each element balances over all that takes part, and every kernel of the refinery gets its reactions
# through that one check. The tests that carry the bead's criteria pass, each by its name, and each card has the same digest on every machine.
#
# Usage: scripts/e2e/bd_057_reaction_closure.sh [OUT]. OUT is evidence/BD-057 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-057 bd_057_reaction_closure "${1:-evidence/BD-057}" <<'TABLE'
forl-balance bd_057 every_card_of_the_chain_closes_at_any_extent a_card_with_one_wrong_coefficient_is_refused_with_its_whole_residual the_planted_cards_are_refused_with_102_and_exit_3 the_largest_coefficients_are_counted_without_wrapping
forl-balance bd_057_reactions combustion_and_reforming_have_the_same_atoms_on_both_sides bad_formula_or_unbalanced_card_is_refused_on_load a_desulfurization_card_without_its_sulfide_is_refused_on_load
forl-balance bd_057_attributed_reactions hds_debits_cut_atoms_and_actual_molecules_with_every_other_account_preserved preparation_checks_actual_layout_formulas_and_rejects_ambiguous_coordinates
forl-unitops smr fx_edr_20_shared_columns_have_exact_known_products
TABLE
