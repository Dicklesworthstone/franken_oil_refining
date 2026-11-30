#!/usr/bin/env bash
# BD-001 end to end: the owner-ruling registry, the generated packet and the delivery receipt, on the real
# repository files. No mocks.
#
# Steps (bead BD-001, "End-to-end scripts"):
#   1  the Day-1 checker on registries/owner_rulings.toml: exit 0; 21 OPEN-OWN rows, the owner-routed rows
#      (OPEN-DATA-03 with alias OPEN-DEL-02, OPEN-DEL-01, OPEN-DEL-03, OPEN-SEC-01), 1 Superseded (OPEN-SEC-02) and the
#      lead-ratified OPEN-R1-04; the row count equals the declared count
#   2  the checker on tests/fixtures/bd_001/planted_ruled_without_adr.toml: non-zero, the row id on stderr
#   3  regenerate docs/owner/packet.md and docs/owner/rulings_rendering.md: byte-identical to the committed copies;
#      the first queue row is OPEN-DATA-03 / OPEN-DEL-02 with 2026-12-15
#   4  exactly the six durable-output blockers are flagged (OPEN-OWN-02, -04, -15, -17, -18, -19)
#   5  the delivery receipt: role, UTC, and the BLAKE3 of the TOML, the packet and the rendering equal the files on disk
#   then the gate-profile liveness record (planted defect rejected, honest control accepted) is appended to
#   evidence/BD-001/checker.jsonl
#
# Budget (§72.2 rule 8): the checker and the generator declare cores 1, memory <= 256 MiB, wall <= 60 s; each call
# runs under `timeout 60`, and the checker records the wall time and peak memory it used.
# Exit: 0 all pass | the step number (1-6) of the first failed assertion.
# Output: one JSON line per step on stdout, also appended to $FORL_E2E_OUT when it is set.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 6
OR=(timeout -k 5 60 python3 scripts/owner/owner_rulings.py --bead-map planning/beads_conversion/bd_map.json)
EV=evidence/BD-001
PLANTED=tests/fixtures/bd_001/planted_ruled_without_adr.toml
WORK=tests/.work/bd001-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
log() {
  local line
  line=$(printf '{"step": "%s", "utc": "%s"%s}' "$1" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${2:+, $2}")
  echo "$line"
  if [ -n "${FORL_E2E_OUT:-}" ]; then echo "$line" >> "$FORL_E2E_OUT"; fi
}
fail() { log "$1" "\"ok\": false, \"why\": $(python3 -c 'import json,sys; print(json.dumps(sys.argv[1]))' "$2")"; exit "$1"; }
jget() { python3 -c 'import json,sys; d=json.loads(open(sys.argv[1]).read().strip().splitlines()[-1]); print(json.dumps(eval(sys.argv[2], {}, {"d": d})))' "$@"; }

# 1 — honest registry
"${OR[@]}" check --log "$EV/checker.jsonl" > "$WORK/honest.json" 2> "$WORK/honest.err"
code=$?
[ "$code" -eq 0 ] || fail 1 "the checker rejected the committed registry (exit $code): $(head -c 400 "$WORK/honest.err")"
counts=$(jget "$WORK/honest.json" 'd["counts"]')
python3 - "$WORK/honest.json" <<'PY' || fail 1 "the counts are not 21 OPEN-OWN + 4 owner-routed + 1 Superseded + OPEN-R1-04, or the declared count differs"
import json, sys
c = json.loads(open(sys.argv[1]).read().strip().splitlines()[-1])["counts"]
ok = (c["open_own"] == 21 and sorted(c["owner_routed"]) == ["OPEN-DATA-03", "OPEN-DEL-01", "OPEN-DEL-03", "OPEN-SEC-01"]
      and c["superseded"] == ["OPEN-SEC-02"] and c["lead_ratified"] == ["OPEN-R1-04"] and c["rows"] == c["declared"] == 27)
sys.exit(0 if ok else 1)
PY
log 1 "\"ok\": true, \"verdict\": \"accepted\", \"counts\": $counts, \"within_budget\": $(jget "$WORK/honest.json" 'd["within_budget"]')"

# 2 — planted Ruled row without its ADR file
"${OR[@]}" --registry "$PLANTED" check --log "$EV/checker.jsonl" > "$WORK/planted.json" 2> "$WORK/planted.err"
code=$?
[ "$code" -ne 0 ] || fail 2 "the planted fixture was accepted"
grep -q "OPEN-OWN-02" "$WORK/planted.err" || fail 2 "stderr does not name the planted row OPEN-OWN-02"
rules=$(jget "$WORK/planted.json" 'sorted({r["rule"] for r in d["rejections"]})')
[ "$rules" = '["ruled_without_adr"]' ] || fail 2 "expected only ruled_without_adr, got $rules"
log 2 "\"ok\": true, \"verdict\": \"rejected\", \"exit\": $code, \"rules\": $rules, \"stderr\": $(python3 -c 'import json,sys; print(json.dumps(open(sys.argv[1]).read().strip()))' "$WORK/planted.err")"

# 3 — the packet regenerates byte for byte, the queue opens with OPEN-DATA-03 on 2026-12-15
"${OR[@]}" render --check-only > "$WORK/render.json" || fail 3 "the regenerated packet or rendering differs from the committed copy: $(cat "$WORK/render.json")"
first=$(grep -m1 '^| 1 |' docs/owner/packet.md)
case "$first" in
  *"OPEN-DATA-03 / OPEN-DEL-02"*"2026-12-15"*) ;;
  *) fail 3 "the first queue row is not OPEN-DATA-03 / OPEN-DEL-02 with 2026-12-15: $first" ;;
esac
head1=$(grep -m1 '^## ' docs/owner/packet.md)
[ "$head1" = "## 1. The ruling queue" ] || fail 3 "the packet's first section is not the ruling queue: $head1"
log 3 "\"ok\": true, \"packet_blake3\": \"$(b3sum --no-names docs/owner/packet.md)\", \"rendering_blake3\": \"$(b3sum --no-names docs/owner/rulings_rendering.md)\""

# 4 — exactly the six blockers, in the registry and in the rendering
want='["OPEN-OWN-02", "OPEN-OWN-04", "OPEN-OWN-15", "OPEN-OWN-17", "OPEN-OWN-18", "OPEN-OWN-19"]'
got=$(jget "$WORK/honest.json" 'd["counts"]["durable_output_blockers"]')
[ "$got" = "$want" ] || fail 4 "the registry flags $got"
rend=$(grep -o '^| OPEN-[A-Z0-9-]*' docs/owner/rulings_rendering.md | cut -c3- | python3 -c 'import json,sys; print(json.dumps(sorted(sys.stdin.read().split())))')
[ "$rend" = "$want" ] || fail 4 "the rendering lists $rend"
log 4 "\"ok\": true, \"blockers\": $got"

# 5 — the delivery receipt matches the files on disk
"${OR[@]}" verify-delivery > "$WORK/delivery.json" || fail 5 "the delivery receipt does not match the files on disk: $(cat "$WORK/delivery.json")"
log 5 "\"ok\": true, \"delivery\": $(cat "$WORK/delivery.json")"

# liveness record (gate profile): planted defect rejected, honest control accepted
python3 - "$EV/checker.jsonl" "$WORK/honest.json" "$WORK/planted.json" <<'PY' || fail 6 "could not write the liveness record"
import datetime, json, os, platform, subprocess, sys
log, honest, planted = sys.argv[1:4]
h = json.loads(open(honest).read().strip().splitlines()[-1])
p = json.loads(open(planted).read().strip().splitlines()[-1])
b3 = lambda f: "blake3:" + subprocess.run(["b3sum", "--no-names", f], capture_output=True, text=True, check=True).stdout.strip()
rec = {"profile": "gate", "record": "liveness", "gate": "BD-001-day1-checker",
       "utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
       "planted_defect": {"fixture": "tests/fixtures/bd_001/planted_ruled_without_adr.toml",
                          "fixture_blake3": b3("tests/fixtures/bd_001/planted_ruled_without_adr.toml"),
                          "result": p["verdict"], "rules": sorted({r["rule"] for r in p["rejections"]})},
       "honest_control": {"registry": "registries/owner_rulings.toml", "result": h["verdict"]},
       "verifier": {"script": "scripts/owner/owner_rulings.py", "blake3": b3("scripts/owner/owner_rulings.py")},
       "trust_root": {"registry_blake3": b3("registries/owner_rulings.toml"),
                      "plan": "planning/plan_parts/13_partX.md", "plan_blake3": b3("planning/plan_parts/13_partX.md")},
       "host": f"{platform.machine()}-{platform.system().lower()}", "record_path": log,
       "budget": h["budget"], "used": h["used"], "within_budget": h["within_budget"] and p["within_budget"]}
ok = rec["planted_defect"]["result"] == "rejected" and rec["honest_control"]["result"] == "accepted" and rec["within_budget"]
with open(log, "a") as fh:
    fh.write(json.dumps(rec, sort_keys=True) + "\n")
print(json.dumps({"liveness_ok": ok}))
sys.exit(0 if ok else 1)
PY
log done "\"ok\": true"
