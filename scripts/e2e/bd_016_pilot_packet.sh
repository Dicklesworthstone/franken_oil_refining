#!/usr/bin/env bash
# BD-016 end to end: the pilot packet, the outreach log and the planted fixtures, on the real committed files. No mocks.
#
# Steps (bead BD-016, "End-to-end scripts"):
#   1  the content check on the committed packet and outreach log: exit 0
#   2  the packet BLAKE3 equals the digest in the latest outreach-log line for it: `packet_sent` when the delivery
#      lead has sent it, otherwise `packet_prepared`. A missing `packet_sent` is reported as PENDING (needs the owner),
#      never invented
#   3  an `ot_review_opened` line (role, UTC) is looked for; when it is absent the review is reported PENDING (needs
#      the owner and the site's OT/cyber reviewer role, not done). No `ot_review_passed` line may exist (BD-229's)
#   4  the planted fixtures fail with their expected item names
#   5  the unit tests pass
# Exit: 0 all pass | the failing step number. Output: JSON line per step on stdout and in evidence/BD-016/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
PP=(timeout -k 5 60 python3 scripts/delivery/pilot_packet.py)
EV=evidence/BD-016
FX=tests/fixtures/bd_016
LOGF=docs/delivery/pilot_outreach_log.jsonl
WORK=tests/.work/bd016-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-016","test":"scripts/e2e/bd_016_pilot_packet.sh","log_profile":"e2e",
"step":sys.argv[1],"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4]}
d.update(json.loads(sys.argv[5])); print(json.dumps(d, sort_keys=True))' "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${4:-{\}}")
  echo "$line"; echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

"${PP[@]}" check > "$WORK/check.json" 2> "$WORK/check.err"
code=$?
[ "$code" -eq 0 ] || fail 1 content_check "the content check exited $code: $(head -c 600 "$WORK/check.err")"
cp "$WORK/check.json" "$EV/check_output.json"
cp "$LOGF" "$EV/outreach_log.jsonl"
log 1 content_check true "{\"packet_blake3\":\"$(b3sum --no-names docs/delivery/pilot_packet.md)\",\"check_output_blake3\":\"$(b3sum --no-names "$EV/check_output.json")\",\"outreach_log_blake3\":\"$(b3sum --no-names "$LOGF")\"}"

/bin/cat > "$WORK/step2.py" <<'PY'
import json, subprocess
cur = "blake3:" + subprocess.run(["b3sum", "--no-names", "docs/delivery/pilot_packet.md"], capture_output=True, text=True).stdout.strip()
lines = [json.loads(l) for l in open("docs/delivery/pilot_outreach_log.jsonl") if l.strip()]
sent = [l for l in lines if l["act"] == "packet_sent"]
prep = [l for l in lines if l["act"] == "packet_prepared"]
last = (sent or prep)[-1]
act, dg = last["act"], last["artefact_digest"]
assert dg == cur, "%s digest %s != packet %s" % (act, dg, cur)
print(json.dumps({"matched_act": last["act"], "role": last["role"], "utc": last["utc"],
                  "sent": bool(sent), "status": "sent" if sent else "PENDING: needs the owner (delivery lead), not done"}))
PY
detail=$(python3 "$WORK/step2.py" 2>&1) || fail 2 packet_digest "the packet digest does not match the latest outreach-log line: $detail"
log 2 packet_digest true "$detail"

/bin/cat > "$WORK/step3.py" <<'PY'
import json
lines = [json.loads(l) for l in open("docs/delivery/pilot_outreach_log.jsonl") if l.strip()]
assert not [l for l in lines if l["act"] == "ot_review_passed"], "ot_review_passed is owned by BD-229"
op = [l for l in lines if l["act"] == "ot_review_opened"]
if op:
    assert op[-1]["role"] and op[-1]["utc"].endswith("Z")
print(json.dumps({"ot_review_opened": bool(op), "ot_review_passed": False,
                  "status": "opened" if op else "PENDING: request prepared; opening needs the owner (delivery lead) and the site OT/cyber reviewer role, not done"}))
PY
detail=$(python3 "$WORK/step3.py" 2>&1) || fail 3 ot_review "the review record is wrong: $detail"
log 3 ot_review true "$detail"

while IFS=: read -r kind file needle; do
  if [ "$kind" = packet ]; then "${PP[@]}" check-packet --packet "$FX/$file" > /dev/null 2> "$WORK/p.err"; else
    "${PP[@]}" check-log --log "$FX/$file" > /dev/null 2> "$WORK/p.err"; fi
  code=$?
  [ "$code" -eq 1 ] || fail 4 planted "$file exited $code, expected 1"
  grep -q -- "$needle" "$WORK/p.err" || fail 4 planted "$file: stderr does not name '$needle': $(head -c 300 "$WORK/p.err")"
done <<'EOF'
packet:packet_missing_historian.md:historian extract
packet:packet_missing_lims.md:LIMS extract
packet:packet_missing_noegress.md:no-egress
packet:packet_missing_gdata02.md:G-DATA-02
packet:packet_missing_phrase.md:not offered before M5
packet:packet_offers_write_class.md:external-write class offered
packet:packet_offers_egress.md:data egress offered
packet:packet_p_pilot_probability.md:p_pilot probability
packet:packet_prose_offers_write.md:external-write or egress offered
log:log_extra_key_name.jsonl:not allowed
log:log_extra_key_email.jsonl:not allowed
log:log_non_utc.jsonl:not UTC
log:log_role_is_personal_name.jsonl:line 2
log:log_role_is_email.jsonl:e-mail
log:log_review_passed.jsonl:ot_review_passed
EOF
"${PP[@]}" check-log --log "$FX/log_honest_data_steward.jsonl" > /dev/null 2>&1 || fail 4 planted "the honest data-steward line was rejected"
log 4 planted true '{"planted_rejected":15,"honest_control_accepted":1}'

python3 -W ignore::ResourceWarning scripts/delivery/test_bd_016.py > "$WORK/tests.out" 2>&1 || fail 5 unit_tests "unit tests failed: $(tail -c 600 "$WORK/tests.out")"
cp "$WORK/tests.out" "$EV/unit_tests.out"
ran=$(grep -o '^Ran [0-9]* tests' "$WORK/tests.out" | grep -o '[0-9]*')
log 5 unit_tests true "{\"ran\":$ran,\"result\":\"OK\",\"output_blake3\":\"$(b3sum --no-names "$EV/unit_tests.out")\"}"
log done done true '{}'
