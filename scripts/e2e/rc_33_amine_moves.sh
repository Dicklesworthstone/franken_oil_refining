#!/usr/bin/env bash
# RC-33.90: an amine plant that moves. The CO2 plant beside the refinery at Mongstad in ten settings at rest and through three changes, and all of it a
# second time without FORL. About two minutes, most of them for building.
#
#   rc_33_amine_moves.sh OUT
#
#   1  the test plant_amine_moves (forl-unitops)
#   2  without FORL: amine_moves_reference.py calculates the plant again, compares its table and fits MEA's constants again
#   3  it must refuse its table with one flow 1 in 100,000 off, and with a row missing
#   4  the example `amine_moves tests` gives the stamped forecast, row by row
#   5  that comparison must notice one flow 1 in 1,000 off
#   6  the judgment as it was stamped, from the kept forecast and the kept curves of the plant: the same verdicts; and the forecast passes against itself
#   7  the example `amine_moves`: what the plant does when its gas, its heat or its solvent falls by a fifth
#   8  writes OUT/<host triple>/{tests,again,forecast,judged,falls}.txt and log.jsonl, a line for each check (ts, step, check, ok, seconds, counted)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_amine_moves.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" <<'EOF'
import datetime, json, pathlib, re, subprocess, sys, tempfile, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
log, failed = [], 0
PLANT = pathlib.Path("tests/fixtures/plant")
script = lambda *more: [sys.executable, "-B", "scripts/plant/amine_moves_reference.py", *map(str, more)]
example = ["cargo", "run", "--quiet", "--locked", "--release", "-p", "forl-flowsheet", "--example", "amine_moves"]
last = lambda text: (text.strip().splitlines() or [""])[-1][-170:]


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    log.append({"ts": now, "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<16}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def rows(text):
    return {tuple(line.split("\t")[:2]): [float(n) for n in line.split("\t")[2:4]] for line in text.splitlines()[1:] if line}


def apart(ours, theirs):
    """The greatest distance in kg/s. Rows that only one side has are none."""
    if set(ours) != set(theirs) or len(ours) < 3_000:
        return float("inf")
    gaps = [abs(a - b) for key in ours for a, b in zip(ours[key], theirs[key], strict=True)]
    return max(gaps) if all(gap == gap for gap in gaps) else float("inf")


with tempfile.TemporaryDirectory() as folder:
    done, seconds = run(["cargo", "test", "--locked", "-p", "forl-unitops", "--test", "plant_amine_moves", "--", "--nocapture", "--test-threads=1"])
    (out / "tests.txt").write_text(done.stdout, encoding="utf-8")
    passed = re.search(r"test result: ok\. (\d+) passed; 0 failed", done.stdout)
    tell(1, "test", done.returncode == 0 and passed is not None and int(passed[1]) == 5, seconds, f"{passed[1] if passed else 0} tests", done.stderr)

    done, seconds = run(script("--check"))
    (out / "again.txt").write_text(done.stdout, encoding="utf-8")
    tell(2, "again", done.returncode == 0, seconds, last(done.stdout), done.stdout + done.stderr)

    table = (PLANT / "amine_moves_reference.tsv").read_text(encoding="utf-8").splitlines()
    i = next(i for i, line in enumerate(table) if line.startswith("gas_down\t120\t"))
    cells = table[i].split("\t")
    cells[3] = repr(float(cells[3]) * 1.00001)
    for name, wrong in (("table-fault", table[:i] + ["\t".join(cells)] + table[i + 1 :]), ("row-missing", table[:i] + table[i + 1 :])):
        path = pathlib.Path(folder) / f"{name}.tsv"
        path.write_text("\n".join(wrong) + "\n", encoding="utf-8")
        done, seconds = run(script("--check", path))
        tell(3, name, done.returncode == 1, seconds, last(done.stdout), done.stdout + done.stderr)

    done, seconds = run([*example, "--", "tests"])
    (out / "forecast.txt").write_text(done.stdout, encoding="utf-8")
    stamped, ours = (PLANT / "amine_moves_forecast.tsv").read_text(encoding="utf-8"), done.stdout
    gap = apart(rows(ours), rows(stamped)) if done.returncode == 0 else float("inf")
    tell(4, "forecast", gap <= 2.1e-5, seconds, f"{len(rows(ours)) if ours else 0} rows, at most {gap:.1e} kg/s from the stamped ones", done.stderr)
    spoiled = rows(stamped)
    spoiled["solvent_down", "200"][0] *= 1.001
    gap = apart(rows(ours), spoiled) if ours else 0.0
    tell(5, "forecast-fault", 2.1e-5 < gap < 1, 0.0, f"at most {gap:.1e} kg/s")

    said = lambda text: " ".join(re.findall(r"^\d .*: (HOLDS|FAILS|UNDECIDED)$", text, re.M))
    done, seconds = run(script("--judge", PLANT / "amine_moves_forecast.tsv", PLANT / "amine_moves_answers.tsv"))
    (out / "judged.txt").write_text(done.stdout, encoding="utf-8")
    tell(6, "judgment", done.returncode == 0 and said(done.stdout) == "FAILS FAILS FAILS FAILS HOLDS FAILS", seconds, said(done.stdout), done.stdout + done.stderr)
    done, seconds = run(script("--judge", PLANT / "amine_moves_forecast.tsv", PLANT / "amine_moves_forecast.tsv"))
    tell(6, "judged-itself", done.returncode == 0 and said(done.stdout) == " ".join(["HOLDS"] * 6), seconds, said(done.stdout), done.stdout + done.stderr)

    done, seconds = run(example)
    (out / "falls.txt").write_text(done.stdout, encoding="utf-8")
    ways = re.findall(r"^# (\w+) less by a fifth: .* after ([\d.]+) min, nine tenths after ([\d.]+) min", done.stdout, re.M)
    tell(7, "falls", done.returncode == 0 and len(ways) == 4, seconds, "half and nine tenths of the way: " + ", ".join(f"{n} {a} and {b} min" for n, a, b in ways), done.stderr)

(out / "log.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in log), encoding="utf-8")
sys.exit(failed)
EOF
