#!/usr/bin/env bash
# RC-33.79: a cooling tower that draws its own air, and the water that two great towers at Opole lost in two years, foretold. Takes about a minute.
#
#   rc_33_draught.sh OUT
#
#   1  the test draught closes the books of a tower without a fan and holds the foretold losses against twelve classes of weather and power
#   2  scripts/plant/draught_reference.py finds the tower and every foretold number again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one loss is wrong by 2 in 1,000
#   4  it must refuse a copy in which one cooled water is wrong by 0.05 K
#   5  writes OUT/<host triple>/{test,second}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each verdict
#      (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. What the measured losses say of
# the foretold ones stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_draught.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" <<'EOF'
import concurrent.futures, datetime, json, os, pathlib, subprocess, sys, tempfile, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
# The calculations run side by side, so each keeps to one core.
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1"}


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


NAMES = ["better_than_the_balance", "books", "calm_air", "cooled_water", "every_class", "slope"]
done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "draught", "--", "--nocapture"])
(out / "test.txt").write_text(done.stdout)
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
names = sorted(words[0] for words in verdicts)
classes = sum("number opole-" in line for line in done.stdout.splitlines())
good = done.returncode == 0 and names == NAMES and classes == 12
tell(1, "test", good, seconds, f"{classes} measured classes, verdicts on {', '.join(names)}", done.stderr)

# Not in isolated mode: it takes the tower and the figures from others beside it.
script = [sys.executable, "-B", "scripts/plant/draught_reference.py", "--check"]
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]
table = pathlib.Path("tests/fixtures/plant/draught_foretold.tsv").read_text(encoding="utf-8").splitlines()
head = next(line for line in table if not line.startswith("#")).split("\t")
first = next(i for i, line in enumerate(table) if line.startswith("1\t"))


def planted(column, change):
    cells = table[first].split("\t")
    cells[head.index(column)] = repr(change(float(cells[head.index(column)])))
    return "\n".join([*table[:first], "\t".join(cells), *table[first + 1 :]]) + "\n"


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(3) as pool:
    folder = pathlib.Path(folder)
    faults = {"lost_t_h": lambda x: x * 1.002, "cooled_c": lambda x: x + 0.05}
    for name, change in faults.items():
        (folder / f"{name}.tsv").write_text(planted(name, change), encoding="utf-8")
    whole = pool.submit(run, script)
    wrong = {name: pool.submit(run, [*script, "--table", str(folder / f"{name}.tsv")]) for name in faults}
    done, took = whole.result()
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0 and "second calculation holds" in done.stdout, took, last(done), done.stdout + done.stderr)
    for step, (name, one) in enumerate(wrong.items(), 3):
        done, took = one.result()
        tell(step, f"{name.split('_')[0]}-fault", done.returncode == 1 and f"class 1 {name}" in done.stdout, took, last(done), done.stdout + done.stderr)

log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
