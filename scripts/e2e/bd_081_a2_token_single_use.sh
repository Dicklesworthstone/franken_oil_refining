#!/usr/bin/env bash
# BD-081 end to end: a token releases one action once, and what it reserves counts against every limit or against none. The tests that carry the
# bead's criteria pass, each by its name.
#
# Usage: scripts/e2e/bd_081_a2_token_single_use.sh [OUT]. OUT is evidence/BD-081 if nothing is said. For budget, exit codes and files see named_tests.py.
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I scripts/e2e/named_tests.py BD-081 bd_081_a2_token_single_use "${1:-evidence/BD-081}" <<'TABLE'
forl-warrant bd_081 double_spend_and_digest_swap_refuse_303 chain_breaks_303_revoked_device_307_and_gym_to_real_309 fx_edr_08_known_answer_epochs_and_planted_check_then_commit subcase_payload_goldens_validate_against_catalogue_with_exact_exit_6 property_10k_single_use_tokens_and_cumulative_reservations a_reservation_spends_exactly_what_was_checked a_token_releases_only_what_its_approver_saw a_reservation_counts_against_every_limit_or_none a_certificate_needs_the_signature_of_the_root a_grant_needs_its_signature_and_keeps_its_own_limit
forl-warrant --doc
TABLE
