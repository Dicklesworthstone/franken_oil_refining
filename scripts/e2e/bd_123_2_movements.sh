#!/usr/bin/env bash
# BD-123.2 end to end: random days of receipts, charges, rundowns, transfers, blends and liftings, each move in the ledger once and with one event, and every
# tank closed atom by atom from the ledger alone; the ten numbers of a custody transfer; what is refused; and a chain that no flipped byte survives.
# The tests that carry the criteria pass, each by its name, wherever they stand. What a licensed table may not do (508, 509) is forl-src's, and that no format
# of a ledger freezes before the owner has ruled (304) is forl-store's.
#
# Usage: scripts/e2e/bd_123_2_movements.sh [OUT]. OUT is evidence/BD-123.2 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-123.2 bd_123_2_movements "${1:-evidence/BD-123.2}" <<'TABLE'
forl-tankage bd_123_2 one_event_per_movement ledger_event_bijection_by_movement_id planted_duplicate_id_plus_omitted_id_same_count_rejected internal_has_no_ticket custody_requires_ha a_product_leaves_only_with_its_certificate a_lineup_keeps_the_classes_apart draw_movement_receipt_digest hash_chain a_record_binds_every_fact nothing_may_move_while_a_tank_is_out a_refused_blend_moves_nothing
forl-tankage bd_123_2 mpms_worked_example ctl_invariants custody_measurement_fields another_reading_is_another_measurement custody_grade_refusal user_table_licensed_grade custody_grade_digest_mismatch stage_skip_refused
forl-tankage --doc
forl-qty bd_044 worked_example_20_5_public_equation_noncustody custody_request_without_hook_refuses_209_and_delivers_noncustody licensed_hook_without_valid_receipt_is_noncustody_209 licensed_bytes_carry_rights_label_and_no_export_api nsv_only_from_gsv_with_sw gsv_to_gsv_twice_refuses_105
forl-claim bd_046 volumes_and_fractions_are_read_back_as_they_were_written
forl-src bd_035 tier_c_into_pack_508 derived_redistribution_509
forl-store bd_034_2_migration migration_lock_provisional
TABLE
