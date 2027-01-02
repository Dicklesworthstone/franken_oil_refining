#!/usr/bin/env bash
# BD-360 end to end: what the laboratory's models of D5191, D4737, D613 and D6890 report comes out as it was measured and as it is registered (ORC-09), each
# number under its own key. A dose of cetane improver moves only the two engine numbers, biodiesel gets no index, and a number that nobody brought along is
# asked for (506). A prediction counts only if the book of seals holds it and its result came later (510).
# The tests that carry the bead's criteria pass, each by its name. Then the run of G-XT-03:M1 is written down, whatever its verdict: on fuels that forl-tankage's
# ledger blended, it has to tell the honest laboratory from five that are wrong in one place.
#
# Usage: scripts/e2e/bd_360_lab_blend_workflow.sh [OUT]. OUT is evidence/BD-360 if nothing is said. For budget, exit codes and files see named_tests.py and gate_run.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:-evidence/BD-360}
said=0
python3 -I scripts/e2e/named_tests.py BD-360 bd_360_lab_blend_workflow "$out" <<'TABLE' || said=$?
forl-lab bd_360 the_ledgers_blends_are_read_as_data five_real_oils_have_the_index_that_was_printed the_index_flatters_two_venezuelan_diesels control_liquids_come_out_within_the_limits_that_a_laboratory_checks dvpe_vs_tvp_two_keys rvp_index_worked ethanol_raises_the_pressure_as_it_was_measured ethanol_poured_in_by_itself_makes_the_same_blend orc09_known_answers orc09_cci_51727 d4737_vs_d613 improver_moves_only_engine_keys biodiesel_out_of_domain an_index_from_cuts_is_that_of_their_own_distillation missing_tvp_506_pending air_in_ethanol_is_not_known blend_input_is_data real_site_accuracy_212 status_and_edition_kept receipt_sealed_before_result prediction_receipt_late_refuses receipt_bound_to_seal_event nobody_makes_a_card_of_something_that_is_no_liquid
forl-lab bd_354 a_prediction_counts_only_if_it_was_sealed_before_its_result a_measurement_is_no_prediction
forl-assay bd_360_way_back there_and_back_is_the_same_curve one_median_and_one_gap_by_hand what_the_procedure_does_not_reach_has_no_way_back
forl-vv/vv-m1 bd_360_gate ledger_blends_match_fixtures gate_run_recorded_observed the_honest_laboratory_passes
TABLE
# 0: all pass. 3: a test failed, and the gate may still have a verdict.
[[ $said == 0 || $said == 3 ]] || exit "$said"
python3 -I scripts/e2e/gate_run.py G-XT-03 M1 "$out" forl-vv/vv-m1/bd_360_gate
exit "$said"
