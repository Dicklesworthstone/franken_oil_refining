#!/usr/bin/env bash
# RC-33.52: how far does a published law foretell what boils above the end of a crude's assay? 37 crudes, whose last cuts are hidden from it, and Merey, which
# was foretold before the distillation of its residue was read. It fails on the 37. Takes under a minute with the build.
#
#   rc_33_heavy_end.sh OUT
#
#   1  scripts/plant/heavy_end_reference.py must calculate its table again (needs NumPy and SciPy; PYTHON names the interpreter)
#   2  the same script prints the score of the law and of both rivals
#   3  it prints the score with B = 1.5 for every oil, as the paper has it, which was calculated after the answers were known
#   4  the test heavy_end does the sums with the library's law and compares them with that table, with the posted forecast and with the rule of the bead
#   5  writes OUT/<host triple>/{second,score,published,test}.txt and log.jsonl. The log has a line for each step (ts, step, check, ok, seconds), one for
#      each number of the test (ts, known_c, crude, quantity, forl, second, ok) and one for each verdict (ts, verdict, text). In a number's line `ok` means
#      that both calculations agree within what the rule allows
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_heavy_end.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import datetime, json, pathlib, subprocess, sys, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
reference = [sys.executable, "scripts/plant/heavy_end_reference.py"]
steps = (
    ("second", [*reference, "--check"]),
    ("score", [*reference, "--score"]),
    ("published", [*reference, "--published"]),
    ("test", ["cargo", "test", "--locked", "-p", "forl-assay", "--test", "heavy_end", "--", "--nocapture", "--test-threads=1"]),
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
    print(f"{step} {name:<10}{'ok' if ok else 'FAILED'}")
    print("\n".join("    " + line for line in lines if "number " not in line))
    if not ok:
        print(done.stderr[-2000:], file=sys.stderr)
        failed = failed or step
numbers = [line.split("number ", 1)[1].split() for line in lines if "number " in line]
verdicts = [line.split("verdict ", 1)[1].split(" ", 1) for line in lines if "verdict " in line]
for known, crude, quantity, forl, second, allowed in numbers:
    ok = abs(float(forl) - float(second)) <= float(allowed)
    log.append({"ts": now(), "known_c": int(known), "crude": crude, "quantity": quantity, "forl": float(forl), "second": float(second), "ok": ok})
    if not ok:
        print(f"{known} {crude} {quantity}: {forl} and {second}", file=sys.stderr)
        failed = failed or 5
for name, text in verdicts:
    log.append({"ts": now(), "verdict": name, "text": text})
# 37 crudes twice with 5 numbers each, Leona's 2 and 5 times 3, Merey's 2 and 3.
if (len(numbers), len(verdicts)) != (392, 4):
    print(f"{len(numbers)} numbers and {len(verdicts)} verdicts instead of 392 and 4", file=sys.stderr)
    failed = failed or 5
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
PY
