#!/usr/bin/env bash
# RC-33.50: a crude tower as a unit of the network, on Leona crude in the network's components. Calculated twice. Takes about a minute with the build.
#
#   rc_33_crude_network.sh OUT
#
#   1  scripts/plant/leona_reference.py must calculate tests/fixtures/plant/leona_reference.tsv again: the trays, the crude and where each component goes
#      (needs NumPy and SciPy; PYTHON names the interpreter)
#   2  the test crude_network runs the kernel, closes its books and compares it with the library's tower, with that table and with the rule of the bead
#   3  writes OUT/<host triple>/{second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each number
#      (ts, product, quantity, forl, second, ok) and one for each verdict (ts, verdict, text). `product` is a product, the crude, or a stage of the
#      tower. `ok` means that both calculations agree within the bead's limit: 0.1 K for a stage, 0.001 for the share of a component that goes with a
#      product, and 0.001 wt% for the crude
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_network.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("second", [sys.executable, "scripts/plant/leona_reference.py", "--check"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "crude_network", "--", "--nocapture", "--test-threads=1"]),
)
log, lines, failed = [], [], 0
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
for step, (name, command) in enumerate(steps, 1):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    (out / f"{name}.txt").write_text(done.stdout)
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    ok = done.returncode == 0 and bool(lines)
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<7}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for product, quantity, forl, second in numbers:
    ok = abs(float(forl) - float(second)) <= (0.1 if product == "stage" else 0.001)
    log.append({"ts": now(), "product": product, "quantity": quantity, "forl": float(forl), "second": float(second), "ok": ok})
    if not ok:
        print(f"{product} {quantity}: {forl} and {second}", file=sys.stderr)
        failed = failed or 3
log.extend({"ts": now(), "verdict": name, "text": text} for name, text in verdicts)
if (len(numbers), len(verdicts)) != (269, 3):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 269 and 3", file=sys.stderr)
    failed = failed or 3
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
