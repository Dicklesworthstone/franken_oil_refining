#!/usr/bin/env bash
# BD-019 end to end: the watch-list readout check on the real docs/delivery/watch_list.md and the real stored pages.
# No mocks.
#
# Steps (bead BD-019, "End-to-end scripts"):
#   1  the readout check on docs/delivery/watch_list.md: exit 0
#   2  the four acceptance-named systems are present by exact name (plus the fifth, the academic-merger item)
#   3  BLAKE3 of each fetched page (stored outside git) is recomputed and equals the digest recorded in the entry
#      and in evidence/BD-019/pages.jsonl; a stale page (unreachable at capture) is reported, not hidden
#   4  the readout row (phase WK0, UTC, entries digest, verdict) is appended to evidence/BD-019/readout.jsonl
#   5  the unit tests (honest controls and planted defects) pass
# The verdict never blocks: exit 0 means the check and recomputation passed, whatever the verdict.
# Exit: 0 all pass | the failing step number. Output: JSON line per step on stdout and in evidence/BD-019/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
WL=(timeout -k 5 60 python3 scripts/delivery/watch_list.py)
EV=evidence/BD-019
WORK=tests/.work/bd019-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
mkdir -p "$WORK" "$EV"
log() {
  local line
  line=$(python3 -c 'import json,sys; d={"bead":"BD-019","test":"scripts/e2e/bd_019_watch_list.sh","log_profile":"e2e",
"step":sys.argv[1],"name":sys.argv[2],"ok":sys.argv[3]=="true","ts_utc":sys.argv[4]}
d.update(json.loads(sys.argv[5])); print(json.dumps(d, sort_keys=True))' "$1" "$2" "$3" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${4:-{\}}")
  echo "$line"; echo "$line" >> "$EV/e2e.jsonl"
}
fail() { log "$1" "$2" false "$(python3 -c 'import json,sys; print(json.dumps({"why": sys.argv[1]}))' "$3")"; exit "$1"; }

"${WL[@]}" check > "$WORK/check.json" 2> "$WORK/check.err"
code=$?
[ "$code" -eq 0 ] || fail 1 readout_check "the readout check exited $code: $(head -c 600 "$WORK/check.err")"
cp "$WORK/check.json" "$EV/check_output.json"
log 1 readout_check true "{\"watch_list_blake3\":\"$(b3sum --no-names docs/delivery/watch_list.md)\",\"check_output_blake3\":\"$(b3sum --no-names "$EV/check_output.json")\"}"

for name in "Honeywell Forge Plant Cognition" "AspenTech AVA" "BCG agentic optimizer" "Physics-free agent benchmarks" "2503.22057"; do
  n=$(grep -c "^item = .*$name" docs/delivery/watch_list.md)
  [ "$n" -eq 1 ] || fail 2 named_systems "the entry for '$name' appears $n times, expected 1"
done
log 2 named_systems true '{"present":["Honeywell Forge Plant Cognition","AspenTech AVA","BCG agentic optimizer","Physics-free agent benchmarks","Academic merger (2503.22057)"]}'

"${WL[@]}" verify-pages > "$WORK/pages.json" 2> "$WORK/pages.err"
code=$?
[ "$code" -eq 0 ] || fail 3 page_digests "page digests do not match stored bytes: $(head -c 600 "$WORK/pages.json")"
python3 - "$EV/pages.jsonl" <<'PY' || fail 3 page_digests "an entry's page digest is not in evidence/BD-019/pages.jsonl"
import json, re, sys
ev = {json.loads(l)["artefact_digest"] for l in open(sys.argv[1]) if l.strip()}
text = open("docs/delivery/watch_list.md", encoding="utf-8").read()
for d in re.findall(r'^blake3 = "([0-9a-f]{64})"', text, re.M):
    assert "blake3:" + d in ev, d
PY
stale=$(grep -c '^stale = true' docs/delivery/watch_list.md)
cp "$WORK/pages.json" "$EV/verify_pages_output.json"
log 3 page_digests true "{\"verify_output\":$(cat "$WORK/pages.json"),\"stale_pages\":$stale}"

"${WL[@]}" readout > "$WORK/readout.json" || fail 4 readout_row "could not emit the readout row"
cat "$WORK/readout.json" >> "$EV/readout.jsonl"
log 4 readout_row true "{\"readout\":$(cat "$WORK/readout.json")}"

python3 -W ignore::ResourceWarning scripts/delivery/test_bd_019.py > "$WORK/tests.out" 2>&1 || fail 5 unit_tests "unit tests failed: $(tail -c 600 "$WORK/tests.out")"
cp "$WORK/tests.out" "$EV/unit_tests.out"
ran=$(grep -o '^Ran [0-9]* tests' "$WORK/tests.out" | grep -o '[0-9]*')
log 5 unit_tests true "{\"ran\":$ran,\"result\":\"OK\",\"output_blake3\":\"$(b3sum --no-names "$EV/unit_tests.out")\"}"
log done done true '{}'
