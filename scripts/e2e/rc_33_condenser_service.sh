#!/usr/bin/env bash
# RC-33.80: two condensers of real power plants, foretold with nothing fitted to them. Takes about a minute.
#
#   rc_33_condenser_service.sh OUT
#
#   1  the test condenser_service gives the stamped forecast again and holds it against new tubes at Humboldt Bay and five loads of a Polish unit
#   2  scripts/plant/condenser_service_reference.py finds all 340 foretold numbers again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one temperature is wrong by 0.02 K
#   4  it must refuse a copy in which one coefficient is wrong by 5 in 1,000
#   5  writes OUT/<host triple>/{test,second}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each verdict
#      (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree. What the real condensers say
# of the forecast stands in the verdicts.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_condenser_service.sh OUT" >&2; exit 1; }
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
    print(f"{step} {check:<18}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


# The two judgments on sea water and on the rivals are printed twice: as the paper prints its table, and with two swapped cells mended.
NAMES = ["authors_formula", "books", "distilled_water", "sea_water", "sea_water", "service_beats_laboratory", "steam_pressure", "two_rivals", "two_rivals", "whole_condenser"]
done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "condenser_service", "--", "--nocapture", "--test-threads=1"])
(out / "test.txt").write_text(done.stdout)
verdicts = [line.split("verdict ", 1)[1].split() for line in done.stdout.splitlines() if "verdict " in line]
names = sorted(words[0] for words in verdicts)
tell(1, "test", done.returncode == 0 and names == NAMES, seconds, f"{len(names)} verdicts on {', '.join(dict.fromkeys(names))}", done.stderr)

# Not in isolated mode: it takes the figures and the laws of water from others beside it.
script = [sys.executable, "-B", "scripts/plant/condenser_service_reference.py", "--check"]
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]
table = pathlib.Path("tests/fixtures/plant/condenser_service_forecast.tsv").read_text(encoding="utf-8").splitlines()


def planted(folder, unit, change):
    """The table with one number of this unit changed."""
    lines = list(table)
    i = next(i for i, line in enumerate(lines) if line.endswith(f"\t{unit}"))
    cells = lines[i].split("\t")
    cells[3] = f"{change(float(cells[3])):.4f}"
    lines[i] = "\t".join(cells)
    path = pathlib.Path(folder) / f"{'temperature' if unit == 'K' else 'coefficient'}.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return [*script, "--table", str(path)]


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(3) as pool:
    commands = [script, planted(folder, "K", lambda x: x + 0.02), planted(folder, "W/(m2 K)", lambda x: x * 1.005)]
    (second, took), *wrong = pool.map(run, commands)
(out / "second.txt").write_text(second.stdout)
tell(2, "second calculation", second.returncode == 0 and last(second) == "the forecast is found again", took, last(second), second.stdout + second.stderr)
for step, check, (done, seconds) in zip((3, 4), ("wrong temperature", "wrong coefficient"), wrong):
    tell(step, check, done.returncode == 1 and last(done) == "NOT the same as the table", seconds, last(done), done.stdout + done.stderr)
log += [{"ts": now(), "verdict": words[0], "words": " ".join(words[1:])} for words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(line) + "\n" for line in log))
sys.exit(failed)
EOF
