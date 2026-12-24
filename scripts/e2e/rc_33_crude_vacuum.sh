#!/usr/bin/env bash
# RC-33.54: Leona's residue divided into pieces, and the vacuum tower of Luján de Cuyo behind the crude tower. Calculated twice. Takes about two minutes with
# the build.
#
#   rc_33_crude_vacuum.sh OUT
#
#   1  scripts/plant/crude_vacuum_reference.py must calculate its table again (needs NumPy and SciPy; PYTHON names the interpreter)
#   2  the same script tells what the tower does with two other curves above the assay's end. It runs beside step 1
#   3  the test residue of forl-assay foretells the next cut of 37 crudes from the last two, against the rule of the bead and both rivals
#   4  the test crude_vacuum of forl-flowsheet holds the pieces, the books of the tower and every stage and product against the table
#   5  writes OUT/<host triple>/{second,told,residue,tower}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for each
#      number (ts, case, quantity, value, measured, second, allowed, ok) and one for each verdict (ts, verdict, text). In a number's line `ok` means that
#      both calculations agree within `allowed`, and `measured` is null where nobody measured it
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_vacuum.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/crude_vacuum_reference.py"]
test = lambda crate, name: ["cargo", "test", "--locked", "-p", crate, "--test", name, "--", "--nocapture", "--test-threads=1"]
steps = (
    ("second", [*reference, "--check"]),
    ("told", [*reference, "--told"]),
    ("residue", test("forl-assay", "residue")),
    ("tower", test("forl-flowsheet", "crude_vacuum")),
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
    log.append({"ts": now(), "step": step, "check": name, "ok": ok, "seconds": round(time.monotonic() - began, 1)})
    print(f"{step} {name:<8}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print((out / f"{name}.err").read_text()[-2000:], file=sys.stderr)
        failed = failed or step


# Two of cargo's builds would only wait for each other.
beside = [(step, name, *begin(name, command)) for step, (name, command) in enumerate(steps[:2], 1)]
for step, (name, command) in enumerate(steps[2:], 3):
    finish(step, name, *begin(name, command))
for one in beside:
    finish(*one)
for name in printed:
    (out / f"{name}.err").unlink()
lines = printed["residue"] + printed["tower"]
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for case, quantity, value, measured, second, allowed in numbers:
    value, second, allowed = (float(x) for x in (value, second, allowed))
    ok = abs(value - second) <= allowed * (1 + 1e-6)
    measured = None if measured == "-" else float(measured)
    log.append({"ts": now(), "case": case, "quantity": quantity, "value": value, "measured": measured, "second": second, "allowed": allowed, "ok": ok})
    if not ok:
        print(f"{case} {quantity}: {value} and {second}", file=sys.stderr)
        failed = failed or 5
log.extend({"ts": now(), "verdict": name, "text": text} for name, text in verdicts)
# The table's rows, but for the two that count the crudes.
rows = len(pathlib.Path("tests/fixtures/plant/crude_vacuum_reference.tsv").read_text().splitlines()) - 3
if (len(numbers), len(verdicts)) != (rows, 5):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of {rows} and 5", file=sys.stderr)
    failed = failed or 5
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
