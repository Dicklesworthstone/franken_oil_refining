# BD-016: pilot outreach packet

Recorded 2026-11-30. Packet `docs/delivery/pilot_packet.md` (BLAKE3 `a4131acff6a686ba0ade6dac324367546e5e66a536540956012e46d0442c6063`);
outreach log `docs/delivery/pilot_outreach_log.jsonl` (`c969243c...`, copied here as `outreach_log.jsonl`); content check
`python3 scripts/delivery/pilot_packet.py check` (output `4340f2ff02cffbc4a3101de6378bb83f917cbd61a0d6765c8d45ec3bc9f7540e`);
tests `python3 scripts/delivery/test_bd_016.py` (28 tests, OK); e2e `scripts/e2e/bd_016_pilot_packet.sh` (15 planted
cases rejected, 1 honest control accepted). Fixtures: `tests/fixtures/bd_016/`.

## Not done: needs the owner

- Packet delivery: the log has `packet_prepared` only. `packet_sent` is pending: needs the owner (delivery lead), not
  done. No candidate site was contacted.
- OT/cyber review: the request text is section 6 of the packet and `review_opened.json` records "request prepared, NOT
  opened". Opening needs the delivery lead and the site OT/cyber reviewer role; no reviewer was contacted. Nothing is
  recorded as opened or passed (a pass is BD-229's).
- OPEN-OWN-03 stays at its default, `p_pilot = 0`; M2-PUBLIC carries M2. No gate is decided.

## Notes

The acts `packet_prepared` and `ot_review_request_prepared` are additions to the bead's act list so the log can state
honestly what was and was not done. Planted names and e-mail addresses in fixtures are fictional placeholders.
