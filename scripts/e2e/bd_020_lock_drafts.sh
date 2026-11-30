#!/usr/bin/env bash
# BD-020 end to end: the seven registry-lock ADR drafts and the premise-attribution validation, on the real
# repository files. No mocks.
#
# Steps (bead BD-020, "End-to-end scripts"):
#   1  the draft check over docs/adr/drafts/: exit 0; seven drafts; the ratifier and unblocked beads of each
#   2  OPEN-OWN-15's status from registries/owner_rulings.toml (BD-001): Default or Ruled{adr}; anything else fails
#   3  the attribution validation on registries/premise_attribution.toml (the NONGOAL rows, ADR-022, the data-lane
#      schema). Default: every record lead_default. Ruled{adr}: the ADR exists, its BLAKE3 equals the row's
#      adr_blake3, and every `owner` record lies inside the ruling's `Confirms:` scope
#   4  liveness (gate profile): the planted NONGOAL-03 owner attribution is rejected, its lead_default twin accepted;
#      the record is appended to evidence/BD-020/gate.jsonl
#   5  the full check output, with every draft's BLAKE3, written to evidence/BD-020/check_output.json
# The human-profile delivery records (`draft_written`, `drafts_delivered`) are appended afterwards, once the drafts'
# commit exists: python3 scripts/owner/lock_drafts.py deliver --commit <sha> --log evidence/BD-020/delivery.jsonl
#
# Budget (§72.2 rule 8): 1 core, <= 256 MiB, <= 60 s per call (each runs under `timeout 60`).
# Exit: 0 all pass | the step number (1-5) of the first failed assertion.
# Output: one JSON line per step on stdout, also appended to evidence/BD-020/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 5
LD=(timeout -k 5 60 python3 scripts/owner/lock_drafts.py)
EV=evidence/BD-020
WORK=tests/.work/bd020-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
TRIPLE="$(uname -m)-$(uname -s | tr '[:upper:]' '[:lower:]')"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-020","test":"scripts/e2e/bd_020_lock_drafts.sh","log_profile":"e2e",
"step":int(sys.argv[1]),"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4],"host":{"triple":sys.argv[5]}}
d.update(json.loads(sys.argv[6])); print(json.dumps(d, sort_keys=True, ensure_ascii=False))' \
    "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$TRIPLE" "${4:-{\}}")
  echo "$line"
  echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

# 1 — the seven drafts
"${LD[@]}" drafts > "$WORK/drafts.json" 2> "$WORK/drafts.err"
code=$?
[ "$code" -eq 0 ] || fail 1 drafts "the draft check exited $code: $(head -c 600 "$WORK/drafts.json")"
detail=$(python3 - "$WORK/drafts.json" <<'PY' || exit 1
import json, sys
d = json.load(open(sys.argv[1]))
assert d["exit"] == 0 and len(d["drafts"]) == 7, d
print(json.dumps({"drafts": [{"draft": x["draft"], "ratifier": f'{x["ratifier"]["role"]}:{x["ratifier"]["ruling_id"]}',
                              "unblocks": x["unblocks"], "blake3": x["digest"]} for x in d["drafts"]]}))
PY
) || fail 1 drafts "the draft summary is not seven drafts with ratifiers"
log 1 drafts true "$detail"

# 2 — OPEN-OWN-15's status
status=$(python3 - <<'PY'
import json, tomllib
rows = {r["id"]: r for r in tomllib.load(open("registries/owner_rulings.toml", "rb"))["ruling"]}
r = rows["OPEN-OWN-15"]
print(json.dumps({"status": r.get("status"), "adr": r.get("adr"), "row_digest": r.get("row_digest")}))
PY
) || fail 2 open_own_15 "registries/owner_rulings.toml has no readable OPEN-OWN-15 row"
st=$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["status"])' "$status")
case "$st" in
  Default|Ruled) log 2 open_own_15 true "$status" ;;
  *) fail 2 open_own_15 "OPEN-OWN-15 status is '$st': expected Default or Ruled{adr}" ;;
esac

# 3 — attribution on the committed records
"${LD[@]}" attribution > "$WORK/attribution.json" 2> "$WORK/attribution.err"
code=$?
[ "$code" -eq 0 ] || fail 3 attribution "the attribution validation exited $code: $(head -c 600 "$WORK/attribution.json")"
detail=$(python3 - "$WORK/attribution.json" "$st" <<'PY' || exit 1
import json, sys, tomllib
d = json.load(open(sys.argv[1]))
a = d["attribution"]
recs = tomllib.load(open("registries/premise_attribution.toml", "rb"))["record"]
if sys.argv[2] == "Default":
    assert all(r["attribution"] == "lead_default" for r in recs), "an owner record under Default"
else:
    assert a.get("adr_blake3") and a.get("confirms"), "a Ruled row without a verified ADR and scope"
print(json.dumps({"records": len(recs), "owner_records": a.get("owner_records", []), "status": a["status"],
                  "confirms": a.get("confirms", []), "owner_registry_blake3": a["owner_registry_blake3"],
                  "row_digest": a.get("row_digest")}))
PY
) || fail 3 attribution "the attribution result does not match OPEN-OWN-15's status"
log 3 attribution true "$detail"

# 4 — liveness: planted rejected, honest twin accepted (gate profile)
"${LD[@]}" liveness --log "$EV/gate.jsonl" > "$WORK/liveness.json" 2> "$WORK/liveness.err"
code=$?
[ "$code" -eq 0 ] || fail 4 liveness "planted not rejected or honest twin not accepted (exit $code): $(head -c 600 "$WORK/liveness.json")"
detail=$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps({"planted": d["planted_defect"]["result"], "honest": d["honest_control"]["result"], "record_path": d["record_path"]}))' "$WORK/liveness.json") \
  || fail 4 liveness "unreadable liveness record"
log 4 liveness true "$detail"

# 5 — evidence: the full check output with every draft's BLAKE3
"${LD[@]}" check --output "$EV/check_output.json" > "$WORK/check.out" 2> "$WORK/check.err"
code=$?
[ "$code" -eq 0 ] || fail 5 evidence "the full check exited $code"
digest=$(b3sum --no-names "$EV/check_output.json") || fail 5 evidence "b3sum failed"
grep -qE '/(Users|Volumes|home)/' "$EV/check_output.json" && fail 5 evidence "an absolute path in check_output.json"
log 5 evidence true "$(python3 -c 'import json,sys; print(json.dumps({"check_output": "evidence/BD-020/check_output.json", "blake3": sys.argv[1]}))' "$digest")"
exit 0
