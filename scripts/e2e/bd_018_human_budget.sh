#!/usr/bin/env bash
# BD-018 end to end: the human-throughput budget registry, its schema check, the planted fixtures and the sizing
# receipt, on the real registry. No mocks.
#
# Steps (bead BD-018, "End-to-end scripts"):
#   1   the schema check on registries/human_budget.toml: exit 0
#   2   the check on each planted fixture: rejected, with the expected role and rule
#   3   the G-WAR-04 salt calendar from the registry (S = 300, f = 0.10, k = 1): 150 approver-days at lambda = 20 and
#       750 at lambda = 4 (section 45.4)
#   4   N_max from the approver line with the floor rule: 20 cards a day
#   4a  the G-SG-01 audit-load sizing, gym and surface arms against the reviewer quota in matching units: both fit;
#       evidence/BD-018/sizing.json is written
#   4b  the sizing planted defects (quota below one arm, undeclared audit rate, unit with no conversion) are refused
#   5   the registry BLAKE3 and every output digest are written to the evidence JSONL
#   6   the unit tests pass
# Budget (section 72.2 rule 8): 1 core, <= 256 MiB, <= 60 s per call (each runs under `timeout 60`).
# Exit: 0 all pass | the failing step number (1 to 6; 41 for 4a, 42 for 4b). Output: JSON line per step on stdout and
# in evidence/BD-018/e2e.jsonl; check lines in evidence/BD-018/checks.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
HB=(timeout -k 5 60 python3 scripts/budget/human_budget.py)
EV=evidence/BD-018
FX=tests/fixtures/bd_018
WORK=tests/.work/bd018-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-018","test":"scripts/e2e/bd_018_human_budget.sh","log_profile":"e2e",
"step":sys.argv[1],"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4]}
d.update(json.loads(sys.argv[5])); print(json.dumps(d, sort_keys=True))' "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${4:-{\}}")
  echo "$line"; echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

# 1 — honest registry
"${HB[@]}" check --log "$EV/checks.jsonl" --case honest > "$WORK/honest.json" 2> "$WORK/honest.err"
code=$?
[ "$code" -eq 0 ] || fail 1 schema_check "the committed registry was rejected (exit $code): $(head -c 500 "$WORK/honest.err")"
cp "$WORK/honest.json" "$EV/check_output_honest.json"
log 1 schema_check true "{\"registry_blake3\":\"$(b3sum --no-names registries/human_budget.toml)\",\"verdict\":\"accepted\"}"

# 2 — planted fixtures, each with its expected role and rule
while IFS=: read -r file role rule; do
  "${HB[@]}" check --registry "$FX/$file" --log "$EV/checks.jsonl" --case "${file%.toml}" > "$WORK/p.json" 2> "$WORK/p.err"
  code=$?
  [ "$code" -eq 1 ] || fail 2 planted_rejected "$file exited $code, expected 1 (rejected)"
  grep -q "role=$role $rule:" "$WORK/p.err" || fail 2 planted_rejected "$file: stderr lacks role=$role $rule: $(head -c 300 "$WORK/p.err")"
done <<'EOF'
reject_approver_negative.toml:approver:quota_negative
reject_sponsor_missing.toml:sponsor:role_missing
reject_reviewer_no_unit.toml:reviewer:unit_missing
reject_reviewer_no_source.toml:reviewer:source_missing
reject_triple_120_5_20.toml:approver:approver_inconsistent
reject_remainder_121_6_21.toml:approver:approver_inconsistent
reject_zero_minutes_per_card.toml:approver:approver_zero_minutes_per_card
reject_undeclared_reviewer_hours.toml:reviewer:quota_undeclared
reject_key_ceremony_no_quota.toml:key_ceremony:quota_missing
reject_label_missing.toml:reviewer:label_invalid
reject_reviewer_claims_fact.toml:reviewer:label_claims_plan_value
EOF
for f in accept_zero_quota_sponsor.toml accept_remainder_121_6_20.toml; do
  "${HB[@]}" check --registry "$FX/$f" --log "$EV/checks.jsonl" --case "${f%.toml}" > /dev/null 2>&1 || fail 2 planted_rejected "honest boundary fixture $f was rejected"
done
log 2 planted_rejected true '{"rejected":11,"accepted_boundaries":2}'

# 3, 4, 4a — the sizing receipt
"${HB[@]}" size --log "$EV/checks.jsonl" --out "$EV/sizing.json" > "$WORK/size.json" 2> "$WORK/size.err"
code=$?
[ "$code" -eq 0 ] || fail 41 sizing "sizing exited $code: $(head -c 500 "$WORK/size.err")"
python3 - "$EV/sizing.json" <<'PY' || fail 3 salt_calendar "the salt calendar or N_max does not match section 45.4"
import json, sys
r = json.load(open(sys.argv[1]))
c = r["salt_calendar_approver_days"]
assert c["S=300,f=0.10,k=1,lambda=20"] == 150 and c["S=300,f=0.10,k=1,lambda=4"] == 750 and c["S=300,f=0.05,k=1,lambda=20"] == 300, c
assert r["approver_line"]["n_max"] == 20, r["approver_line"]
PY
log 3 salt_calendar true '{"approver_days_lambda20":150,"approver_days_lambda4":750,"approver_days_f005":300}'
log 4 n_max true '{"n_max":20,"rule":"floor(120/6)"}'
python3 - "$EV/sizing.json" <<'PY' || fail 41 sizing_arms "both G-SG-01 arms must be recorded and fit"
import json, sys
r = json.load(open(sys.argv[1]))
arms = {x["arm"]: x for x in r["consumers"] if x["consumer"] == "G-SG-01"}
assert sorted(arms) == ["gym", "surface"] and all(x["fits"] and x["unit"] == "h/week" for x in arms.values()), arms
assert not r["rejections"]
PY
log 41 sizing_arms true "{\"sizing_blake3\":\"$(b3sum --no-names "$EV/sizing.json")\",\"gym_h_per_week\":$(python3 -c 'import json; print([x["demand"] for x in json.load(open("evidence/BD-018/sizing.json"))["consumers"] if x.get("arm")=="gym"][0])'),\"reviewer_quota_h_per_week\":$(python3 -c 'import json; print([x["quota"] for x in json.load(open("evidence/BD-018/sizing.json"))["consumers"] if x.get("arm")=="gym"][0])')}"

# 4b — sizing planted defects
for pair in size_reject_reviewer_below_one_arm.toml:sizing_demand_exceeds_quota size_reject_undeclared_audit_rate.toml:sizing_audit_rate_undeclared size_reject_unit_without_conversion.toml:sizing_unit_unconvertible size_reject_salts_beyond_cap.toml:sizing_demand_exceeds_quota; do
  f=${pair%%:*}; rule=${pair##*:}
  "${HB[@]}" size --registry "$FX/$f" --log "$EV/checks.jsonl" > "$WORK/s.json" 2> "$WORK/s.err"
  code=$?
  [ "$code" -eq 3 ] || fail 42 sizing_planted "$f exited $code, expected 3"
  grep -q "$rule:" "$WORK/s.err" || fail 42 sizing_planted "$f: stderr lacks $rule"
done
log 42 sizing_planted true '{"refused":4}'

# 5 — digests
log 5 digests true "{\"registry_blake3\":\"$(b3sum --no-names registries/human_budget.toml)\",\"check_output_blake3\":\"$(b3sum --no-names "$EV/check_output_honest.json")\",\"sizing_blake3\":\"$(b3sum --no-names "$EV/sizing.json")\"}"

# 6 — unit tests
python3 -W ignore::ResourceWarning scripts/budget/test_bd_018.py > "$WORK/tests.out" 2>&1 || fail 6 unit_tests "unit tests failed: $(tail -c 600 "$WORK/tests.out")"
cp "$WORK/tests.out" "$EV/unit_tests.out"
ran=$(grep -o '^Ran [0-9]* tests' "$WORK/tests.out" | grep -o '[0-9]*')
log 6 unit_tests true "{\"ran\":$ran,\"result\":\"OK\",\"output_blake3\":\"$(b3sum --no-names "$EV/unit_tests.out")\"}"
log done done true '{}'
