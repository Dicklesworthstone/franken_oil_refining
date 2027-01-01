#!/usr/bin/env bash
# BD-058 end to end: 100,000 steps of a small refinery close in every account, and each planted defect stops it. With the named fixtures of G-SP-01's
# M0 arm: the grain of a nanomole, the prolongation of refractory sulfur, and the known answers of combustion and reforming.
# OUT/<triple>/e2e.jsonl has the digest of the whole ledger. It has to be the same on aarch64 and x86-64, and the test holds it to the one it names.
#
# Usage: scripts/e2e/bd_058_c0_freeze_property.sh [OUT]. OUT is evidence/BD-058 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-058 bd_058_c0_freeze_property "${1:-evidence/BD-058}" <<'TABLE'
forl-balance bd_058 a_hundred_thousand_steps_close_in_every_account the_refinery_stops_at_every_planted_fault a_tank_that_outgrows_its_column_is_refused
forl-balance bd_055_origin_split a_full_tank_can_be_split
forl-balance bd_056_molecules a_split_nanomole_and_carries_of_opposite_sign_close_in_femtograms
forl-balance bd_052_maps a_child_has_the_sulfur_for_its_refractory_part
forl-balance bd_376 the_known_answers_close_through_the_audit_of_a_step every_planted_defect_is_refused_and_its_honest_twin_passes
TABLE
