#!/usr/bin/env bash
# RC-33.51: a refinery that starts from crude. Calculated twice. Takes three to five minutes with the build.
#
#   rc_33_crude_refinery.sh OUT
#
#   1  examples/crude_refinery.rs runs from Leona crude to every product, closes the heat of the whole site to 0 J and says that its lane is synthetic
#   2  scripts/plant/crude_refinery_reference.py must calculate tests/fixtures/plant/crude_refinery_reference.tsv again (needs NumPy and SciPy; PYTHON
#      names the interpreter). It runs beside step 3
#   3  the test crude_refinery closes the books of the whole site, compares every stream and stage between the crude and the reformer's products with that
#      table, and holds the sizes and the refusals against the rule of the bead
#   4  writes OUT/<host triple>/{example,second,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each
#      number (ts, unit, quantity, of, forl, second, allowed, ok) and one for each verdict (ts, verdict, text)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_refinery.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
steps = (
    ("example", ["cargo", "run", "--locked", "-q", "-p", "forl-flowsheet", "--example", "crude_refinery"]),
    ("second", [sys.executable, "scripts/plant/crude_refinery_reference.py", "--check"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "crude_refinery", "--", "--nocapture", "--test-threads=1"]),
)
log, printed, failed = [], {}, 0
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")


def begin(name, command):
    with open(out / f"{name}.txt", "w") as text, open(out / f"{name}.err", "w") as errors:
        return time.monotonic(), subprocess.Popen(command, stdout=text, stderr=errors)


def finish(step, name, began, running):
    global failed
    code = running.wait()
    lines = printed[name] = [line for line in (out / f"{name}.txt").read_text().splitlines() if line.strip()]
    ok = code == 0 and bool(lines)
    if name == "example":
        ok = ok and lines[-1] == "lane=synthetic gate_eligible=false" and json.loads(lines[-2])["energy_residual_j"] == 0
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<8}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line and '"unit"' not in line))
    if not ok:
        print((out / f"{name}.err").read_text()[-2000:], file=sys.stderr)
        failed = failed or step


# Two of cargo's builds would only wait for each other.
finish(1, *(steps[0][0], *begin(*steps[0])))
running = [(step, name, *begin(name, command)) for step, (name, command) in enumerate(steps[1:], 2)]
for one in running:
    finish(*one)
for name in printed:
    (out / f"{name}.err").unlink()
lines = printed["test"]
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for unit, quantity, of, forl, second, allowed in numbers:
    forl, second, allowed = (float(x) for x in (forl, second, allowed))
    ok = abs(forl - second) <= allowed * (1 + 1e-6)
    log.append({"ts": now(), "unit": unit, "quantity": quantity, "of": of, "forl": forl, "second": second, "allowed": allowed, "ok": ok})
    if not ok:
        print(f"{unit} {quantity}: {forl} and {second}", file=sys.stderr)
        failed = failed or 4
log.extend({"ts": now(), "verdict": name, "text": text} for name, text in verdicts)
rows = len(pathlib.Path("tests/fixtures/plant/crude_refinery_reference.tsv").read_text().splitlines()) - 1
if (len(numbers), len(verdicts)) != (rows, 3):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of {rows} and 3", file=sys.stderr)
    failed = failed or 4
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
