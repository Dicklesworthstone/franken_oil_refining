#!/usr/bin/env bash
# BD-376.1 end to end: one layout says what each slot of the refinery's basis is, and nothing but a molecule leaves it as one. The tests that carry the
# bead's criteria pass, each by its name, and the layout has the same digest on every machine.
#
# Usage: scripts/e2e/bd_376_1_component_layout.sh [OUT]. OUT is evidence/BD-376.1 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-376.1 bd_376_1_component_layout "${1:-evidence/BD-376.1}" <<'TABLE'
forl-basis bd_376_1 the_layout_counts_its_slots_and_its_width only_a_defined_species_is_a_molecule a_crosswalk_row_of_another_kind_is_refused_when_it_is_bound a_layout_has_one_order_and_every_kind_moves_its_digest
forl-stream bd_052_census complete_census_and_material_projection_share_the_same_layout only_the_ester_brings_oxygen
forl-balance bd_376_component_layout both_renewable_lumps_and_the_cut_refuse_molecular_binding content_identity_binds_slots_state_formula_revision_and_nonmolecular_references
TABLE
