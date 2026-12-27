#!/usr/bin/env bash
# RC-33.85: how thick the oils run. Two mixing rules against the mixtures of two papers, and the refinery's oils a second time. About a minute.
#
#   rc_33_viscosity.sh OUT [DAY]
#
#   1  the tests viscosity, mixtures and crude of forl-assay: the library's rules, and the stamped forecast of every mixture
#   2  without FORL: mixtures_reference.py finds the stamped forecast again and judges it (judgments 1 to 6)
#   3  it must refuse that forecast with one number wrong
#   4  without FORL: viscosity_reference.py calculates its table of the refinery's oils again
#   5  it must refuse that table with one viscosity 1 in 100,000 off
#   6  with a state file DAY (.tsv or .tsv.gz) of examples/crude_state.rs: the same for every hour of it (judgment 7)
#   7  it must refuse that day with one viscosity off, and with one that is missing
#   8  writes OUT/<host triple>/{assay,mixtures,oils,day}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each
#      verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree and everything is as it was judged.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_viscosity.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, state = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1"}
PLANT = pathlib.Path("tests/fixtures/plant")
AS_JUDGED = {"1": "fails", "2": "holds", "3": "fails", "4": "fails", "5": "fails", "6": "undecided"}
script = lambda name, *more: [sys.executable, "-B", f"scripts/plant/{name}_reference.py", *more]
last = lambda text: (text.strip().splitlines() or [""])[-1][-150:]


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<18}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def wrong(path, row, column, change, folder):
    """A copy of a table with one cell changed. A day is large, so its lines are read one by one."""
    copy, planted = pathlib.Path(folder) / f"{len(list(pathlib.Path(folder).iterdir()))}_{path.name.removesuffix('.gz')}", None
    opener = gzip.open if path.name.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as old, open(copy, "w", encoding="utf-8") as new:
        for line in old:
            cells = line.rstrip("\n").split("\t")
            if planted is None and row(cells):
                right, cells[column] = cells[column], change(cells[column])
                assert cells[column] != right, f"{right} is still {right}: no fault was planted"
                planted, line = right, "\t".join(cells) + "\n"
            new.write(line)
    assert planted is not None, "no row for the fault"
    return str(copy)


with tempfile.TemporaryDirectory() as folder:
    tests = ["viscosity", "mixtures", "crude"]
    done, seconds = run(["cargo", "test", "--locked", "-p", "forl-assay", *(word for name in tests for word in ("--test", name)), "--", "--nocapture", "--test-threads=1"])
    (out / "assay.txt").write_text(done.stdout, encoding="utf-8")
    passed = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", done.stdout)]
    tell(1, "test-assay", done.returncode == 0 and len(passed) == len(tests) and min(passed) > 0, seconds, f"{sum(passed)} tests in {len(passed)} programs", done.stderr)

    done, seconds = run(script("mixtures", "--check"))
    (out / "mixtures.txt").write_text(done.stdout, encoding="utf-8")
    judged = {line.split()[1]: line.split(" ", 1)[1] for line in done.stdout.splitlines() if line.startswith("verdict ")}
    found = {number: words.split()[1] for number, words in judged.items()}
    tell(2, "mixtures", done.returncode == 0 and found == AS_JUDGED, seconds, ", ".join(f"{n} {word}" for n, word in found.items()), done.stderr)

    copy = wrong(PLANT / "mixtures_forecast.tsv", lambda cells: cells[1:3] == ["burgas viscosity (weight)", "forl"], 3, lambda v: f"{float(v) * 1.00001:.6f}", folder)
    done, seconds = run(script("mixtures", "--check", "--stamped", copy))
    tell(3, "mixtures-fault", done.returncode != 0 and "another one" in done.stderr, seconds, last(done.stderr), done.stdout)

    done, seconds = run(script("viscosity", "--check"))
    (out / "oils.txt").write_text(done.stdout, encoding="utf-8")
    tell(4, "oils", done.returncode == 0, seconds, last(done.stdout), done.stderr)

    copy = wrong(PLANT / "viscosity_reference.tsv", lambda cells: cells[1].startswith("viscosity_"), 2, lambda v: repr(float(v) * 1.00001), folder)
    done, seconds = run(script("viscosity", "--check", "--table", copy))
    tell(5, "oils-fault", done.returncode == 1 and "largest difference 1.0e-05" in done.stdout, seconds, last(done.stdout), done.stdout + done.stderr)

    if state:
        done, seconds = run(script("viscosity", "--day", state))
        (out / "day.txt").write_text(done.stdout, encoding="utf-8")
        holds = done.returncode == 0
        judged["7"] = f"7 {'holds' if holds else 'fails'} {last(done.stdout)}"
        tell(6, "day", holds, seconds, last(done.stdout), done.stderr)
        row = lambda cells: len(cells) == 7 and cells[0] == "3600" and cells[2].startswith("viscosity_") and cells[3] != ""
        faults = [("off", lambda v: repr(float(v) * 1.00001), "1.0e-05"), ("missing", lambda _: "", "1 wrong")]
        for name, change, words in faults:
            done, seconds = run(script("viscosity", "--day", wrong(pathlib.Path(state), row, 3, change, folder)))
            tell(7, f"day-{name}", done.returncode == 1 and words in done.stdout, seconds, last(done.stdout), done.stdout + done.stderr)

lines = log + [{"ts": now(), "verdict": number, "words": words} for number, words in judged.items()]
(out / "log.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines), encoding="utf-8")
sys.exit(failed)
EOF
