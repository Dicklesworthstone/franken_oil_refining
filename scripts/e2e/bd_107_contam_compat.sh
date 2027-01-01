#!/usr/bin/env bash
# BD-107 end to end: a crude's salts, metals, water, sediment and acids from its assay through the desalter and the crude unit, what nobody measured,
# and the screen for asphaltenes on the TOY pair of §15.6, in both orders of addition and with oil whose origin is no longer known.
# The tests that carry the bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_107_contam_compat.sh [OUT]. OUT is evidence/BD-107 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-107 bd_107_contam_compat "${1:-evidence/BD-107}" <<'TABLE'
forl-assay bd_107 tan_to_every_cut a_measured_crude_may_have_less_oxygen_than_its_acids_need unknown_contaminant_203 a_profile_that_cannot_be_is_refused what_is_known_is_part_of_the_identity the_toy_pair_of_the_plan order_of_addition an_answer_says_what_it_rests_on residual_origin_unresolved the_rest_is_no_better_and_no_worse_than_said
forl-assay compat same_bulk_properties_do_not_decide_compatibility an_oil_without_a_threshold_gets_its_margin_from_its_partner
forl-unitops bd_107_crude a_crude_brings_every_contaminant_to_the_crude_unit what_nobody_measured_makes_no_crude the_light_ends_say_nothing_about_contaminants a_slate_and_a_cargo_keep_the_acid desalter_split_salts_close_nmol
forl-balance bd_056 hydrolysis_settles_water_carry_on_the_second_step_and_neutralization_closes
forl-stream bd_054 the_worked_acid_number_needs_its_oxygen
TABLE
