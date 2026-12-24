#!/usr/bin/env bash
# RC-33.63: a preheat train with one number for all exchangers, against three refineries, and FORL's own train over a day. Takes a few minutes.
#
#   rc_33_preheat_train.sh OUT [DAY]
#
#   1  scripts/plant/preheat_train_reference.py calculates the three refineries again without FORL and must find the numbers of
#      tests/fixtures/plant/preheat_train_reference.tsv
#   2  it must refuse a copy of that table in which one temperature is wrong by 0.02 K
#   3  the test preheat_train compares FORL with that table, with the refineries, with the rivals and with the forecasts that were stamped before
#      the answers were read. Every number that it prints must stand in the table
#   4  that comparison must refuse the same output with one temperature wrong by 0.02 K
#   5  the test plant_figures holds the table of printed figures to its form. That each figure stands on its page is checked by
#      scripts/plant/check_figures.py, which needs the papers
#   6  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz). The script of step 1 calculates its train again
#      from what comes to it, every temperature within 0.01 K
#   7  it must refuse the same day with one temperature wrong by 0.02 K
#   8  writes OUT/<host triple>/{second,test,figures,day}.txt and log.jsonl: a line for each check (ts, check, ok, seconds, counted), one for each
#      foretold number (ts, case, quantity, forecast, plant, second, ok) and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if the train is good:
# that both forecasts miss the plants is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_preheat_train.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
script = [sys.executable, "-I", "scripts/plant/preheat_train_reference.py"]
cargo = lambda *words: ["cargo", *words]
test = lambda crate, name: cargo("test", "--locked", "-p", crate, "--test", name, "--", "--nocapture", "--test-threads=1")
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<16}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


table = pathlib.Path("tests/fixtures/plant/preheat_train_reference.tsv").read_text(encoding="utf-8").splitlines()
second = {tuple(line.split("\t")[:2]): float(line.split("\t")[2]) for line in table[1:]}
with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    done, seconds = run([*script, "--check"])
    (out / "second.txt").write_text(done.stdout)
    tell(1, "second", done.returncode == 0, seconds, done.stdout.strip(), done.stderr)

    row = next(i for i, line in enumerate(table) if line.startswith("south-africa\theater_inlet\t"))
    case, quantity, value = table[row].split("\t")
    faulty = [*table[:row], f"{case}\t{quantity}\t{float(value) + 0.02:.9f}", *table[row + 1 :]]
    (folder / "table.tsv").write_text("\n".join(faulty) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--check", str(folder / "table.tsv")])
    tell(2, "second-fault", done.returncode == 1 and "largest gap 2.0e-02" in done.stdout, seconds, done.stdout.strip(), done.stderr)

    done, seconds = run(test("forl-flowsheet", "preheat_train"))
    (out / "test.txt").write_text(done.stdout)
    # What the test calls first_law and second_law are two rows of the table, and its units stand under the law that they set.
    names = {("gothenburg", "units"): ("first-law", "units"), ("suez", "units"): ("second-law", "units"),
             ("south-africa", "first_law"): ("south-africa", "heater_inlet"), ("south-africa", "second_law"): ("south-africa-second", "heater_inlet")}

    def numbers(lines):
        for line in lines:
            found = re.search(r"number (\S+):(\S+) forecast (\S+)(?: plant (\S+))?$", line)
            if found:
                key = found[1], found[2]
                again = second[names.get(key, key)]
                yield {"case": key[0], "quantity": key[1], "forecast": float(found[3]), "plant": float(found[4]) if found[4] else None, "second": again,
                       "ok": abs(float(found[3]) - again) <= 0.01}

    lines = done.stdout.splitlines()
    told = list(numbers(lines))
    verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
    good = done.returncode == 0 and len(told) == 6 and all(one["ok"] for one in told)
    tell(3, "test", good, seconds, f"{len(told)} numbers, {len(verdicts)} verdicts", done.stderr)

    at = next((i for i, line in enumerate(lines) if "number south-africa:second_law forecast " in line), None)
    if at is not None:
        lines[at] = re.sub(r"forecast (\S+)", lambda found: f"forecast {float(found[1]) + 0.02:.2f}", lines[at])
    wrong = [f"{one['case']}:{one['quantity']}" for one in numbers(lines) if not one["ok"]]
    tell(4, "test-fault", wrong == ["south-africa:second_law"], 0.0, f"refused {wrong}")

    done, seconds = run(test("forl-unitops", "plant_figures"))
    (out / "figures.txt").write_text(done.stdout)
    tell(5, "figures", done.returncode == 0, seconds, " ".join(re.findall(r"\d+ passed", done.stdout)), done.stderr)

    began, day = time.monotonic(), None
    if given:
        body = pathlib.Path(given).read_bytes()
        day = gzip.decompress(body) if given.endswith(".gz") else body
    elif subprocess.run(cargo("build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "crude_state")).returncode == 0:
        example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_state")
        done = subprocess.run([example], capture_output=True)
        day = done.stdout if done.returncode == 0 else None
    if day is None:
        tell(6, "day", False, round(time.monotonic() - began, 1), "no day")
    else:
        (folder / "day.tsv").write_bytes(day)
        done, _ = run([*script, "--day", str(folder / "day.tsv")])
        (out / "day.txt").write_text(done.stdout)
        tell(6, "day", done.returncode == 0, round(time.monotonic() - began, 1), done.stdout.strip(), done.stderr)

        lines = day.decode().split("\n")
        at = next(i for i, line in enumerate(lines) if line.startswith("3600\tPREHEAT/crude.11\ttemperature\t"))
        cells = lines[at].split("\t")
        cells[3] = repr(float(cells[3]) + 0.02)
        lines[at] = "\t".join(cells)
        (folder / "day.tsv").write_text("\n".join(lines), encoding="utf-8")
        done, seconds = run([*script, "--day", str(folder / "day.tsv")])
        found = done.returncode == 1 and "PREHEAT/crude.11 in hour 1," in done.stdout
        tell(7, "day-fault", found, seconds, done.stdout.strip(), done.stderr)

log += [{"ts": now(), **one} for one in told]
log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
for one in told:
    print(f"    {one['case']} {one['quantity']}: forecast {one['forecast']}, plant {one['plant']}, second {one['second']:.6g}")
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
