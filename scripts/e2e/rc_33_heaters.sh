#!/usr/bin/env bash
# RC-33.66: what a refinery's heaters burn for each barrel, held against stack tests in Detroit. Takes a few minutes.
#
#   rc_33_heaters.sh OUT [DAY]
#
#   1  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz)
#   2  scripts/plant/heaters_reference.py calculates the reformer's exchanger, every fire and every test again without FORL, needs SciPy, and must
#      find the numbers of tests/fixtures/plant/heaters_reference.tsv within 0.1 in 100
#   3  it must refuse a copy of that table in which one heat is wrong by 0.2 in 100
#   4  it must refuse the same day with the crude tower's heater giving 10 in 100 more in its first hour
#   5  scripts/plant/check_state.py adds up every fire of the day, and finds the levels of docs/twin.md
#   6  it must refuse the same day with one stack that loses 1 in 1000 more
#   7  the test heaters_per_barrel holds the judgments fast. Every heat that it finds for today's refinery must stand in the table. The crude unit's
#      forecast is older than the desalter (BD-112.1), and the test itself holds it to what was stamped
#   8  that comparison must refuse the same output with one heat wrong by 0.3 in 100
#   9  the test plant_figures holds the table of printed figures to its form. That each figure stands on its page is checked by
#      scripts/plant/check_figures.py, which needs the papers
#  10  writes OUT/<host triple>/{second,state,test,figures}.txt and log.jsonl: a line for each check (ts, check, ok, seconds, counted), one for each
#      stack (ts, stack, found, second, ok) and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if the forecast is good:
# that both forecasts miss Detroit is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_heaters.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
# Not in isolated mode: the script takes the flue gas and the equation of state from others beside it.
script = [sys.executable, "-B", "scripts/plant/heaters_reference.py", "--check"]
state = [sys.executable, "-B", "-I", "scripts/plant/check_state.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
MILLION_BTU = 1055.05585262e6


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def test(crate, name):
    return run(["cargo", "test", "--locked", "-p", crate, "--test", name, "--", "--nocapture", "--test-threads=1"])


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


table = pathlib.Path("tests/fixtures/plant/heaters_reference.tsv").read_text(encoding="utf-8").splitlines()
second = {tuple(line.split("\t")[:2]): float(line.split("\t")[2]) for line in table[1:]}
with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    began, day = time.monotonic(), None
    if given:
        body = pathlib.Path(given).read_bytes()
        day = gzip.decompress(body) if given.endswith(".gz") else body
    elif subprocess.run(["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "crude_state"]).returncode == 0:
        example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_state")
        done = subprocess.run([example], capture_output=True)
        day = done.stdout if done.returncode == 0 else None
    tell(1, "day", day is not None, round(time.monotonic() - began, 1), f"{0 if day is None else day.count(10)} lines")
    if day is None:
        sys.exit(1)
    lines = day.decode().split("\n")

    def changed(name, place, quantity, factor):
        """The day with one number of its first hour changed."""
        at = next(i for i, line in enumerate(lines) if line.startswith(f"0\t{place}\t{quantity}\t"))
        cells = lines[at].split("\t")
        cells[3] = repr(float(cells[3]) * factor)
        path = folder / name
        path.write_text("\n".join([*lines[:at], "\t".join(cells), *lines[at + 1 :]]), encoding="utf-8")
        return str(path)

    good_day = folder / "day.tsv"
    good_day.write_bytes(day)
    done, seconds = run([*script, "--day", str(good_day)])
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, seconds, done.stdout.strip().replace("\n", "; "), done.stderr)

    row = next(i for i, line in enumerate(table) if line.startswith("inter-2018\tfired\t"))
    case, quantity, value = table[row].split("\t")
    (folder / "table.tsv").write_text("\n".join([*table[:row], f"{case}\t{quantity}\t{float(value) * 1.002:.9g}", *table[row + 1 :]]) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--day", str(good_day), "--table", str(folder / "table.tsv")])
    tell(3, "second-fault", done.returncode == 1 and "at inter-2018/fired" in done.stdout, seconds, done.stdout.strip().split("\n")[0], done.stderr)

    done, seconds = run([*script, "--day", changed("hot.tsv", "TOWER/heater", "heat", 1.1)])
    tell(4, "day-fault", done.returncode == 1 and "at TOWER/heater/" in done.stdout, seconds, done.stdout.strip().split("\n")[0], done.stderr)

    def fires(path):
        done, seconds = run([*state, path, *beside])
        checks = [json.loads(line) for line in done.stdout.splitlines()]
        return done, seconds, checks, [one["check"] for one in checks if not one["ok"]]

    done, seconds, checks, wrong = fires(str(good_day))
    (out / "state.txt").write_text(done.stdout)
    burned = next((one["fires"] for one in checks if one["check"] == "fires"), 0)
    tell(5, "state", done.returncode == 0 and not wrong and burned > 0, seconds, f"{len(checks)} checks, {burned} fires", done.stderr)
    done, seconds, checks, wrong = fires(changed("lossy.tsv", "VACUUM/heater", "stack_loss", 1.001))
    tell(6, "state-fault", done.returncode == 1 and wrong == ["fires"], seconds, f"refused {wrong}", done.stderr)

    done, seconds = test("forl-flowsheet", "heaters_per_barrel")
    (out / "test.txt").write_text(done.stdout)

    def heats(lines):
        for line in lines:
            crude = re.search(r"number (crude-[\d-]+):heat now (\S+) foretold \S+ printed", line)
            pair = re.search(r"number reformer-(\d+):heat foretold (\S+) and (\S+) printed", line)
            told = [(crude[1], crude[2])] if crude else [(f"charge-{pair[1]}", pair[2]), (f"inter-{pair[1]}", pair[3])] if pair else []
            for stack, printed in told:
                again = second[stack, "fired"] / MILLION_BTU
                # As near as the last printed digit, and a tenth of a percent.
                digit = 0.5 * 10.0 ** -len(printed.partition(".")[2])
                yield {"stack": stack, "found": float(printed), "second": round(again, 3), "ok": abs(float(printed) - again) <= digit + 1e-3 * again}

    printed = done.stdout.splitlines()
    told = list(heats(printed))
    verdicts = [line.split("verdict ", 1)[1].split() for line in printed if "verdict " in line]
    good = done.returncode == 0 and len(told) == sum(quantity == "fired" for _, quantity in second) and all(one["ok"] for one in told)
    tell(7, "test", good, seconds, f"{len(told)} stacks, {len(verdicts)} verdicts", done.stderr)
    at = next((i for i, line in enumerate(printed) if "number crude-2019-01:heat now " in line), None)
    if at is not None:
        printed[at] = re.sub(r"now (\S+)", lambda found: f"now {float(found[1]) * 1.003:.1f}", printed[at])
    wrong = [one["stack"] for one in heats(printed) if not one["ok"]]
    tell(8, "test-fault", wrong == ["crude-2019-01"], 0.0, f"refused {wrong}")

    done, seconds = test("forl-unitops", "plant_figures")
    (out / "figures.txt").write_text(done.stdout)
    tell(9, "figures", done.returncode == 0, seconds, " ".join(re.findall(r"\d+ passed", done.stdout)), done.stderr)

log += [{"ts": now(), **one} for one in told]
log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
for one in told:
    print(f"    {one['stack']}: found {one['found']}, again {one['second']} million Btu an hour")
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
