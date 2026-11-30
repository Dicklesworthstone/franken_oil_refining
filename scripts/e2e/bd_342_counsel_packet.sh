#!/usr/bin/env bash
# BD-342 end to end: the OPEN-DATA-02 counsel packet on the real repository files, the real stored terms snapshots
# and the real catalogue. No mocks.
#
# Steps (bead BD-342, "End-to-end scripts"):
#   1  the catalogue holds exactly 45 ST rows (planning/research/R5_public_data_catalog.csv)
#   2  every packet row's terms digest equals the BLAKE3 of its stored snapshot bytes (the completeness check)
#   3  the first rows are TCEQ, SCAQMD, BAAQMD, then the CEC
#   4  the delivery record exists with role, UTC and the CURRENT packet digest; every row has a decide-by tied to a
#      public activation. A pending record is reported as pending (needs the owner), never as delivered
#   5  every row without a recorded ruling has default "internal" and no PP
#   6  the unit tests (honest controls and planted defects) pass
# Exit: 0 all pass | the failing step number. Output: one JSON line per step on stdout and in evidence/BD-342/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
EV=evidence/BD-342
OD=(timeout -k 5 120 python3 scripts/counsel/open_data_02.py)
WORK=tests/.work/bd342-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-342","test":"scripts/e2e/bd_342_counsel_packet.sh","log_profile":"e2e",
"step":sys.argv[1],"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4]}
d.update(json.loads(sys.argv[5])); print(json.dumps(d, sort_keys=True))' "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${4:-{\}}")
  echo "$line"; echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

n=$(python3 -c 'import csv; print(sum(1 for r in csv.DictReader(open("planning/research/R5_public_data_catalog.csv", encoding="utf-8")) if r["id"].startswith("ST-")))')
[ "$n" -eq 45 ] || fail 1 catalogue_rows "the catalogue has $n ST rows, expected 45"
log 1 catalogue_rows true '{"st_rows":45}'

"${OD[@]}" check > "$WORK/check.json" 2> "$WORK/check.err"
code=$?
[ "$code" -eq 0 ] || fail 2 digests_recomputed "the completeness check exited $code: $(head -c 600 "$WORK/check.err")"
cp "$WORK/check.json" "$EV/check_output.json"
log 2 digests_recomputed true "{\"rows\":45,\"check_output_blake3\":\"$(b3sum --no-names "$EV/check_output.json")\",\"packet_blake3\":\"$(b3sum --no-names docs/counsel/open_data_02.md)\"}"

python3 - <<'PY' || fail 3 priority_order "the first rows are not TCEQ, SCAQMD, BAAQMD, CEC"
import tomllib
rows = tomllib.load(open("registries/open_data_02_rows.toml", "rb"))["row"]
ids = [r["src_id"] for r in rows]
want = ["SRC:ST-%02d" % n for n in (25, 26, 27, 28, 21, 22, 23, 24, 17, 18, 19, 20, 1, 2, 3, 4, 5, 6, 7, 8, 9)]
assert ids[:21] == want, ids[:21]
assert ids[21:] == ["SRC:ST-%02d" % n for n in range(10, 17)] + ["SRC:ST-%02d" % n for n in range(29, 46)], ids[21:]
PY
log 3 priority_order true '{"first":"TCEQ ST-25..28, SCAQMD ST-21..24, BAAQMD ST-17..20, CEC ST-01..09"}'

detail=$(python3 - <<'PY'
import json, subprocess, tomllib
cur = subprocess.run(["b3sum", "--no-names", "docs/counsel/open_data_02.md"], capture_output=True, text=True).stdout.strip()
recs = [json.loads(l) for l in open("evidence/BD-342/delivery.jsonl") if l.strip()]
assert recs, "no delivery record"
last = recs[-1]
assert last.get("role") and last.get("utc", "").endswith("Z"), "delivery record lacks role or UTC"
assert last["artefact_digest"] == "blake3:" + cur, f"delivery digest {last['artefact_digest']} != packet {cur}"
rows = tomllib.load(open("registries/open_data_02_rows.toml", "rb"))["row"]
assert all("activation" in r["decide_by"]["before"] for r in rows), "a row has no decide-by tied to an activation"
delivered = last["act"] == "packet_delivered" and bool(last.get("channel_receipt_ref"))
assert last["act"] != "packet_delivered" or delivered, "packet_delivered without a channel receipt reference"
print(json.dumps({"delivered": delivered, "status": "delivered" if delivered else "PENDING: needs the owner (delivery lead), not done",
                  "role": last["role"], "utc": last["utc"], "decide_by_rows": len(rows)}))
PY
) || fail 4 delivery_record "the delivery record, its digest or a decide-by is wrong: $detail"
log 4 delivery_record true "$detail"

python3 - <<'PY' || fail 5 uncleared_internal "an uncleared row is not internal, or carries PP"
import tomllib
for r in tomllib.load(open("registries/open_data_02_rows.toml", "rb"))["row"]:
    if r["ruling"] == "Pending":
        assert r["fail_closed_default"].startswith("internal") and not r["pp"] and "tu" in r["rights_current"], r["src_id"]
PY
log 5 uncleared_internal true '{"pending":45}'

python3 -W ignore::ResourceWarning scripts/counsel/test_bd_342.py > "$WORK/tests.out" 2>&1 || fail 6 unit_tests "unit tests failed: $(tail -c 600 "$WORK/tests.out")"
ran=$(grep -o '^Ran [0-9]* tests' "$WORK/tests.out" | grep -o '[0-9]*')
cp "$WORK/tests.out" "$EV/unit_tests.out"
log 6 unit_tests true "{\"ran\":$ran,\"result\":\"OK\",\"output_blake3\":\"$(b3sum --no-names "$EV/unit_tests.out")\"}"
log done done true '{}'
