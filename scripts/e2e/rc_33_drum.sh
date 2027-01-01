#!/usr/bin/env bash
# RC-33.86: a boiler's pressure over time. The runs of a power station from their levels, the refinery's steam main without its boilers' fire, and both a
# second time. RC-33.88: where the water stands in its drum, in the same runs and without the fire. About two minutes, most of them for building.
#
#   rc_33_drum.sh OUT [RECORDS]
#
#   1  the tests boiling and drum (forl-thermo-bridge) and boiler_moves (forl-flowsheet)
#   2  without FORL: drum_reference.py calculates the six runs again from their levels and judges the excerpt
#   3  it must refuse its table with one pressure 1 in 100,000 off, and a forecast with one value 5 kg/cm2 off
#   4  the example boiler_trip, and without FORL the same again
#   5  that must refuse the example's output with one pressure 1 in 100,000 off
#   6  with RECORDS, a folder that holds inputs.tsv and forecast.tsv (the whole records, which may not be passed on): the example boiler_runs returns the
#      stamped forecast of every sample (judgment 7)
#   7  that must refuse a run with one pressure 1 in 100,000 off
#   8  without FORL: drum_level_reference.py calculates the level of the six runs and judges the excerpt of what was foretold, which failed
#   9  it must refuse its table with one level 0.1 mm off
#  10  the example drum_runs on the same settings: every sample as the second calculation has it, and refused with one level 0.1 mm off
#  11  the drum of the refinery's boiler in the output of boiler_trip a second time, and refused with one level 5 mm off
#  12  `forl refinery trip`: who has to give up steam without that fire, a second time without FORL, and refused with one pressure 1 in 100,000 off; also with large boilers
#  13  writes OUT/<host triple>/{tests,judged,trip,runs,level}.txt, shed.json and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for
#      each verdict (ts, verdict, words); those of the level are called L1, L2, L3 and L5
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree and everything is as it was judged.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_drum.sh OUT [RECORDS]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, json, pathlib, re, subprocess, sys, tempfile, time

out, records = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
PLANT = pathlib.Path("tests/fixtures/plant")
# Each tenth sample judges as the whole record did. Only judgment 5 stayed undecided there, because of the samples that no figure shows clearly.
AS_JUDGED = {"1": "fails", "2": "holds", "3": "holds", "4": "fails", "5": "holds", "6": "fails"}
# The level that was foretold failed all five judgments. The fourth needs the whole record.
LEVEL_AS_JUDGED = {"1": "fails", "2": "fails", "3": "fails", "5": "fails"}
script = lambda *more: [sys.executable, "-B", "scripts/plant/drum_reference.py", *map(str, more)]
level = lambda *more: [sys.executable, "-B", "scripts/plant/drum_level_reference.py", *map(str, more)]
example = lambda name: ["cargo", "run", "--quiet", "--locked", "--release", "-p", "forl-flowsheet", "--example", name]
last = lambda text: (text.strip().splitlines() or [""])[-1][-170:]


def run(command, given=None):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, input=given)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<20}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def wrong(text, row, column, change, folder, name):
    """The path of a copy of a table with one cell changed, in the first row that `row` accepts."""
    lines = text.splitlines()
    i = next(i for i, line in enumerate(lines) if row(line.split("\t")))
    cells = lines[i].split("\t")
    right, cells[column] = cells[column], change(float(cells[column]))
    assert float(cells[column]) != float(right), f"{right} is still {right}: no fault was planted"
    lines[i] = "\t".join(cells)
    path = pathlib.Path(folder) / name
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


hair = lambda value: repr(value * 1.00001)
with tempfile.TemporaryDirectory() as folder:
    told = []
    for crate, test in (("forl-thermo-bridge", "boiling"), ("forl-thermo-bridge", "drum"), ("forl-flowsheet", "boiler_moves")):
        done, seconds = run(["cargo", "test", "--locked", "-p", crate, "--test", test, "--", "--nocapture", "--test-threads=1"])
        told.append(done.stdout)
        passed = re.search(r"test result: ok\. (\d+) passed; 0 failed", done.stdout)
        tell(1, f"test-{test}", done.returncode == 0 and passed is not None and int(passed[1]) > 0, seconds, f"{passed[1] if passed else 0} tests", done.stderr)
    (out / "tests.txt").write_text("".join(told), encoding="utf-8")

    done, seconds = run(script("--check"))
    (out / "judged.txt").write_text(done.stdout, encoding="utf-8")
    judged = {line.split()[1]: line.split(" ", 1)[1] for line in done.stdout.splitlines() if line.startswith("short ")}
    found = {number: words.split()[1] for number, words in judged.items()}
    tell(2, "again", done.returncode == 0 and found == AS_JUDGED, seconds, last(done.stdout), done.stdout + done.stderr)

    table, forecast = ((PLANT / f"drum_{name}.tsv").read_text(encoding="utf-8") for name in ("reference", "forecast"))
    done, seconds = run(script("--check", "--table", wrong(table, lambda cells: cells[:2] == ["valve-high", "1090"], 2, hair, folder, "table.tsv")))
    tell(3, "table-fault", done.returncode == 1 and "from the table 1.0e-05" in done.stdout, seconds, last(done.stdout), done.stdout + done.stderr)
    done, seconds = run(script("--check", "--forecast", wrong(forecast, lambda cells: cells[:2] == ["fuel-low", "1500"], 4, lambda v: repr(v + 5.0), folder, "forecast.tsv")))
    tell(3, "forecast-fault", done.returncode == 1, seconds, (done.stdout.splitlines() or [""])[0][-170:], done.stdout + done.stderr)

    done, seconds = run(example("boiler_trip"))
    (out / "trip.txt").write_text(done.stdout, encoding="utf-8")
    trip, tenths = done.stdout, re.findall(r"^# (\S+) times the borrowed size: a tenth lost\tSome\(([\d.]+)\)", done.stdout, re.M)
    tell(4, "trip", done.returncode == 0 and len(tenths) == 3, seconds, "a tenth of the pressure lost after " + ", ".join(f"{float(s):.1f} s ({size})" for size, s in tenths), done.stderr)
    done, seconds = run(script("--trip", out / "trip.txt"))
    tell(4, "trip-again", done.returncode == 0, seconds, last(done.stdout), done.stdout + done.stderr)
    done, seconds = run(script("--trip", wrong(trip, lambda cells: cells[0] == "600", 2, hair, folder, "trip.txt")))
    tell(5, "trip-fault", done.returncode == 1 and "largest difference 1.0e-05" in done.stdout, seconds, last(done.stdout), done.stdout + done.stderr)

    if records:
        inputs, stamped = (pathlib.Path(records) / name for name in ("inputs.tsv", "forecast.tsv"))
        settings, _ = run(script("--settings", inputs))
        done, seconds = run(example("boiler_runs"), settings.stdout)
        (pathlib.Path(folder) / "runs.txt").write_text(done.stdout, encoding="utf-8")
        again, _ = run(script("--runs", stamped, pathlib.Path(folder) / "runs.txt"))
        # What the example prints follows the records too closely to be kept with them absent. The comparison is kept.
        (out / "runs.txt").write_text(again.stdout, encoding="utf-8")
        holds = settings.returncode == done.returncode == again.returncode == 0
        judged["7"] = f"7 {'holds' if holds else 'fails'} {last(again.stdout)}"
        tell(6, "runs", holds, seconds, last(again.stdout), settings.stderr + done.stderr + again.stderr)
        bad, seconds = run(script("--runs", stamped, wrong(done.stdout, lambda cells: cells[:2] == ["feed-high", "150"], 2, hair, folder, "bad.txt")))
        tell(7, "runs-fault", bad.returncode == 1, seconds, last(bad.stdout), bad.stdout + bad.stderr)

    done, seconds = run(level("--check"))
    (out / "level.txt").write_text(done.stdout, encoding="utf-8")
    levels = {line.split()[1]: line.split(" ", 1)[1] for line in done.stdout.splitlines() if line.startswith("short ")}
    found = {number: words.split()[1] for number, words in levels.items()}
    tell(8, "level-again", done.returncode == 0 and found == LEVEL_AS_JUDGED, seconds, last(done.stdout), done.stdout + done.stderr)
    judged |= {f"L{number}": words for number, words in levels.items()}

    table = (PLANT / "drum_level_reference.tsv").read_text(encoding="utf-8")
    off = lambda by: lambda value: repr(value + by)
    done, seconds = run(level("--check", "--table", wrong(table, lambda cells: cells[:2] == ["valve-high", "110"], 2, off(0.1), folder, "level.tsv")))
    tell(9, "level-fault", done.returncode == 1 and "from the table 1.0e-01 mm" in done.stdout, seconds, last(done.stdout), done.stdout + done.stderr)

    settings, _ = run(level("--settings"))
    done, seconds = run(example("drum_runs"), settings.stdout)
    (pathlib.Path(folder) / "drum.txt").write_text(done.stdout, encoding="utf-8")
    again, _ = run(level("--runs", pathlib.Path(folder) / "drum.txt"))
    with (out / "level.txt").open("a", encoding="utf-8") as text:
        text.write(again.stdout)
    tell(10, "level-runs", settings.returncode == done.returncode == again.returncode == 0, seconds, last(again.stdout), settings.stderr + done.stderr + again.stderr)
    bad, seconds = run(level("--runs", wrong(done.stdout, lambda cells: cells[:2] == ["feed-high", "150"], 2, off(0.1), folder, "bad_drum.txt")))
    tell(10, "level-runs-fault", bad.returncode == 1 and "largest difference 1.0e-01 mm" in bad.stdout, seconds, last(bad.stdout), bad.stdout + bad.stderr)

    done, seconds = run(level("--trip", out / "trip.txt"))
    with (out / "level.txt").open("a", encoding="utf-8") as text:
        text.write(done.stdout)
    tell(11, "level-trip", done.returncode == 0, seconds, last(done.stdout), done.stdout + done.stderr)
    bad, seconds = run(level("--trip", wrong(trip, lambda cells: cells[:2] == ["drum", "60"], 2, off(5.0), folder, "bad_trip.txt")))
    tell(11, "level-trip-fault", bad.returncode == 1, seconds, last(bad.stdout), bad.stdout + bad.stderr)

    done, seconds = run(["cargo", "run", "--quiet", "--locked", "--release", "-p", "forl-cli", "--features", "refinery", "--", "refinery", "trip", "--json"])
    (out / "shed.json").write_text(done.stdout, encoding="utf-8")
    again, _ = run(script("--shed", out / "shed.json"))
    tell(12, "shed", done.returncode == again.returncode == 0, seconds, last(again.stdout), done.stderr + again.stdout + again.stderr)
    shed = json.loads(done.stdout or '{"runs": []}')
    for one in shed["runs"][2:3]:
        one["last_bar"] *= 1.00001
    bad = pathlib.Path(folder) / "shed.json"
    bad.write_text(json.dumps(shed), encoding="utf-8")
    bad, seconds = run(script("--shed", bad))
    tell(12, "shed-fault", bad.returncode == 1 and "largest difference 1.0e-05" in bad.stdout, seconds, last(bad.stdout), bad.stdout + bad.stderr)
    # Boilers so large that the main has not settled yet when the run ends.
    done, seconds = run(["cargo", "run", "--quiet", "--locked", "--release", "-p", "forl-cli", "--features", "refinery", "--", "refinery", "trip", "--size", "4000", "--json"])
    large = pathlib.Path(folder) / "shed_large.json"
    large.write_text(done.stdout, encoding="utf-8")
    again, _ = run(script("--shed", large))
    tell(12, "shed-large", done.returncode == again.returncode == 0, seconds, last(again.stdout), done.stderr + again.stdout + again.stderr)

lines = log + [{"ts": now(), "verdict": number, "words": words} for number, words in judged.items()]
(out / "log.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines), encoding="utf-8")
sys.exit(failed)
EOF
