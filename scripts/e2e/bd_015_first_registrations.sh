#!/usr/bin/env bash
# BD-015 end to end: the first public forecast registrations in forecasts/wk0, verified from the archived bytes.
# No mocks: the real ledger, the real RFC 3161 tokens from DigiCert and FreeTSA, and the public commit hashes.
#
# Steps (bead BD-015, "End-to-end scripts"):
#   1  the resolvers' terms pages are re-checked against their classification (514 if changed); then eligibility
#      over forecasts/wk0/questions.json: no refusal, every Pending named, >= 10 public questions in >= 3 families
#   2  the KILL-RET-LEDGER pre-registration: both receipts verify with both verifiers over the committed file, and
#      its proven commit time precedes the first registration's recorded time
#   3  the "forecast registration receipt verifier": forl_forecast.py check re-verifies the chain from genesis,
#      every receipt (independent verifier and pinned oracle, which must agree) and every admission envelope
#   4  the count: counted Forecast-class public registrations by family and lead class (>= 10 across >= 3 families)
#   5  evidence: check_output.json, count.json, report.jsonl (BD-014's report), the `forecast` profile
#      forecast.jsonl and summary.json in evidence/BD-015/, with BLAKE3 digests and no absolute path
#
# Budget (§72.2 rule 8): 1 core, 1 GB, 20 min per call (each runs under `timeout`).
# Exit: 0 all pass | the step number (1-5) of the first failed assertion.
# Output: one JSON line per step on stdout, also appended to evidence/BD-015/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 5
EV=evidence/BD-015
LEDGER=forecasts/wk0
B=(--cores 1 --mem-gb 1 --wall-min 20)
WR=(timeout -k 5 1200 python3 scripts/forecast/wk0_registrations.py)
FF=(timeout -k 5 1200 python3 scripts/forecast/forl_forecast.py --ledger "$LEDGER" "${B[@]}")
WORK=tests/.work/bd015-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
TRIPLE="$(uname -m)-$(uname -s | tr '[:upper:]' '[:lower:]')"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-015","test":"scripts/e2e/bd_015_first_registrations.sh",
"log_profile":"e2e","step":int(sys.argv[1]),"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4],
"host":{"triple":sys.argv[5]}}; d.update(json.loads(sys.argv[6])); print(json.dumps(d, sort_keys=True, ensure_ascii=False))' \
    "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$TRIPLE" "${4:-{\}}")
  echo "$line"
  echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

# 1 — terms, then eligibility
"${WR[@]}" terms "${B[@]}" > "$WORK/terms.json" 2> "$WORK/terms.err" \
  || fail 1 eligibility "a resolver's terms page changed since classification, or the fetch failed: $(head -c 400 "$WORK/terms.json")"
"${WR[@]}" eligibility "${B[@]}" > "$WORK/eligibility.json" 2> "$WORK/eligibility.err" \
  || fail 1 eligibility "the eligibility pass exited non-zero: $(head -c 400 "$WORK/eligibility.err")"
detail=$(python3 - "$WORK/eligibility.json" <<'PY'
import json, sys
qs = json.load(open(sys.argv[1]))["questions"]
pub = [q for q in qs if q["lane"] == "public" and q["status"] == "eligible"]
fams = sorted({q["family"] for q in pub})
bad = [q for q in qs if q["status"] == "refused"]
assert not bad, bad
assert len(pub) >= 10 and len(fams) >= 3, (len(pub), fams)
print(json.dumps({"questions": len(qs), "public_eligible": len(pub), "families": fams,
                  "pending": [{"qid": q["qid"], "name": q["name"]} for q in qs if q["status"] == "pending"]}))
PY
) || fail 1 eligibility "fewer than 10 public questions across 3 families, or a refused question"
log 1 eligibility true "$detail"

# 2 — the pre-registration precedes every forecast
"${WR[@]}" verify-prereg "${B[@]}" > "$WORK/prereg.json" 2> "$WORK/prereg.err" \
  || fail 2 preregistration "the pre-registration does not verify or does not precede the first forecast: $(head -c 600 "$WORK/prereg.json")"
log 2 preregistration true "$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps({k: d[k] for k in ("blake3", "proven_commit_time", "first_recorded", "verified")}))' "$WORK/prereg.json")"

# 3 — the receipt verifier over the whole ledger
"${FF[@]}" check --output "$EV/check_output.json" > "$WORK/check.out" 2> "$WORK/check.err"
code=$?
[ "$code" -eq 0 ] || fail 3 receipt_verifier "forl_forecast.py check exited $code: $(head -c 600 "$WORK/check.out")"
log 3 receipt_verifier true "$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps({"registrations": len(d.get("registrations", [])), "problems": len(d.get("problems", [])), "blake3": sys.argv[2]}))' "$EV/check_output.json" "$(b3sum --no-names "$EV/check_output.json")")"

# 4 — the count
"${WR[@]}" count "${B[@]}" --output "$EV/count.json" > "$WORK/count.out" 2> "$WORK/count.err"
code=$?
[ "$code" -eq 0 ] || fail 4 count "the count does not meet >= 10 across >= 3 families (exit $code): $(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d.get("counted_total"), d.get("families"))' "$EV/count.json" 2>/dev/null)"
detail=$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps({"counted_total": d["counted_total"], "families": d["families"], "by_family_and_lead": d["by_family_and_lead"], "abstentions": d["abstentions"]}))' "$EV/count.json")
log 4 count true "$detail"
python3 - "$EV/count.json" >&2 <<'PY' || fail 4 count "could not print the counted-total table"
import json, sys
d = json.load(open(sys.argv[1]))
print(f"counted total: {d['counted_total']} across {len(d['families'])} families ({', '.join(d['families'])})")
print("  family  lead       n")
for r in d["by_family_and_lead"]:
    print(f"  {r['family']:6}  {r['lead']:9}  {r['n']}")
ex = [r for r in d["registrations"] if not r["counted"]]
print(f"excluded: {len(ex)}")
for why in sorted({"; ".join(r["why"]) for r in ex}):
    print(f"  {sum(1 for r in ex if '; '.join(r['why']) == why):3}  {why}")
PY

# 5 — evidence
"${WR[@]}" evidence "${B[@]}" > "$WORK/evidence.json" 2> "$WORK/evidence.err" \
  || fail 5 evidence "the evidence join failed: $(head -c 400 "$WORK/evidence.json")"
grep -qE '/(Users|Volumes|home)/' "$EV/check_output.json" "$EV/count.json" "$EV/report.jsonl" "$EV/forecast.jsonl" \
  "$EV/summary.json" && fail 5 evidence "an absolute path in the evidence"
log 5 evidence true "$(python3 -c 'import json,sys; n=["check_output.json","count.json","report.jsonl","forecast.jsonl","summary.json"]; print(json.dumps({"blake3": dict(zip(n, sys.argv[1:]))}))' \
  "$(b3sum --no-names "$EV/check_output.json")" "$(b3sum --no-names "$EV/count.json")" "$(b3sum --no-names "$EV/report.jsonl")" \
  "$(b3sum --no-names "$EV/forecast.jsonl")" "$(b3sum --no-names "$EV/summary.json")")"
exit 0
