#!/usr/bin/env bash
# RC-33.65: a refusal keeps its code on the way up, and the reformer's severity card reports the hydrogen that it makes.
#
#   rc_33_refusal_codes.sh OUT
#
#   1  refusal_codes: a flash, a search for a temperature and a network's unit give the code of what refused below them; the cracker's
#      refusals have their codes, and an extent below nothing has the same one for molecules and for lumps
#   2  cracker_coke_and_limits: a regenerator outside its CO/CO2 or O2 range refuses with 106, and a number that is none has no code
#   3  bd_112_ph_flash: a card without a vapor refuses with 106 through the search for a temperature
#   4  bd_057_reactions: an extent that would leave less than nothing refuses with 105, extent_drives_species_negative
#   5  reformer_units_and_yield: the hydrogen in cubic feet is the hydrogen made, and the parts of the feed add up to one
#
# Writes OUT/<host triple>/<test>.txt and log.jsonl, a line for each step (ts, step, check, ok, seconds, passed, failed).
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_refusal_codes.sh OUT" >&2; exit 1; }
out="$1/$(rustc -vV | sed -n 's/^host: //p')"
mkdir -p "$out" || exit 1
step=0 first=0
while read -r crate test; do
  step=$((step + 1)) began=$SECONDS ok=true
  cargo test --locked -p "$crate" --test "$test" -- --nocapture --test-threads=1 >> "$out/$test.txt" 2>&1 < /dev/null || ok=false
  read -r passed failed <<< "$(sed -n 's/^test result: [a-zA-Z]*\. \([0-9]*\) passed; \([0-9]*\) failed.*/\1 \2/p' "$out/$test.txt" | tail -n 1)"
  # A test file that ran nothing proves nothing.
  [ "${passed:-0}" -gt 0 ] || ok=false
  printf '{"ts": "%s", "step": %d, "check": "%s", "ok": %s, "seconds": %d, "passed": %d, "failed": %d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$test" "$ok" "$((SECONDS - began))" "${passed:-0}" "${failed:-0}" >> "$out/log.jsonl"
  echo "$step $test ok=$ok, ${passed:-0} passed, ${failed:-0} failed"
  [ "$ok" = true ] || [ "$first" -ne 0 ] || first=$step
done <<'LIST'
forl-unitops refusal_codes
forl-unitops cracker_coke_and_limits
forl-unitops bd_112_ph_flash
forl-balance bd_057_reactions
forl-unitops reformer_units_and_yield
LIST
exit "$first"
