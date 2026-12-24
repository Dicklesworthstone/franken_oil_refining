#!/usr/bin/env bash
# RC-33.48: does a naphtha's composition follow from its density and boiling range? Calculated twice, against six Kurdish cuts that were foretold before they
# were read. The forecast fails. Takes about a minute with the build.
#
#   rc_33_naphtha.sh OUT
#
#   1  naphtha_forecast.tsv in tests/fixtures/plant must have the digest that was posted on the bead before the answers were read (there as BLAKE3; the
#      SHA-256 of the same bytes stands here)
#   2  scripts/plant/naphtha_reference.py must choose between the laws again and find every number of that table (needs NumPy; PYTHON names the interpreter)
#   3  the same script prints the score of every law
#   4  it repeats the score with FORL's own density curve and with four misread densities set right, which was looked at after the answers were known
#   5  scripts/plant/reformer_reference.py shows what a wrong naphtha does to a reformer (needs SciPy)
#   6  the test naphtha does the sums by itself and compares them with that table and with the rule of the bead
#   7  writes OUT/<host triple>/{digest,second,score,after,reformer,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok,
#      seconds), one for each foretold share (ts, cut, quantity, printed, forl, second, ok) and one for each verdict (ts, verdict, value). In a share's
#      line `ok` means that both calculations agree within 0.001 points. `printed` beside `forl` shows the miss; it is null for the three cuts of Tawke,
#      whose rows do not add up
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_naphtha.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, hashlib, json, pathlib, subprocess, sys, time

POSTED = "2a4f56917b942c347e77c17ccffc53625fbeba4a507f3450184a356d34150424"
plant = pathlib.Path("tests/fixtures/plant")
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/naphtha_reference.py"]
steps = (
    ("second", [*reference, "--choose", "--check"]),
    ("score", [*reference, "--score"]),
    ("after", [*reference, "--after"]),
    ("reformer", [sys.executable, "scripts/plant/reformer_reference.py", "--naphtha"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "naphtha", "--", "--nocapture", "--test-threads=1"]),
)
log, lines = [], []
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
digest = hashlib.sha256((plant / "naphtha_forecast.tsv").read_bytes()).hexdigest()
(out / "digest.txt").write_text(f"{digest}  naphtha_forecast.tsv\n")
log.append({"ts": now(), "step": 1, "check": "digest", "ok": digest == POSTED, "seconds": 0.0})
print(f"1 digest {'ok' if digest == POSTED else 'FAILED'}\n    {digest}  naphtha_forecast.tsv")
failed = 0 if digest == POSTED else 1
for step, (name, command) in enumerate(steps, 2):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<9}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
with open(plant / "figures.tsv", encoding="utf-8") as f:
    printed = {(r["case"], r["quantity"]): r["printed"] for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)}
case = {"TQ1": "taq-taq", "Kirkuk": "kirkuk"}
count = {}
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
for cut, quantity, forl, second in numbers:
    crude, _ = cut.split(":")
    count.setdefault(crude, [])
    if cut not in count[crude]:
        count[crude].append(cut)
    plain = printed[f"naphtha/{case[crude]}-{len(count[crude])}", quantity] if crude in case else None
    ok = abs(float(forl) - float(second)) <= 0.001
    log.append({"ts": now(), "cut": cut, "quantity": quantity, "printed": plain and float(plain), "forl": float(forl), "second": float(second), "ok": ok})
    if not ok:
        print(f"{cut} {quantity}: {forl} and {second}", file=sys.stderr)
        failed = failed or 7
for name, *cells in verdicts:
    log.append({"ts": now(), "verdict": name, "value": [float(cell) for cell in cells]})
if (len(numbers), len(verdicts)) != (27, 7):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 27 and 7", file=sys.stderr)
    failed = failed or 7
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
