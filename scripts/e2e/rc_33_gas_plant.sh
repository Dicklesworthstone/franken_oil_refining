#!/usr/bin/env bash
# RC-33.67: a whole gas plant held against a refinery in China, and the solver on which its columns and the older ones run. Takes a minute or two.
#
#   rc_33_gas_plant.sh OUT [PAPERS]
#
#   1  the test gas_plant holds the judgments fast. Its eight temperatures and four products, and its rival's, must be those of the second calculation's
#      table tests/fixtures/plant/gas_plant_reference.tsv, as near as the last printed digit
#   2  that comparison must refuse the same output with one temperature wrong by 0.02 K
#   3  scripts/plant/gas_plant_reference.py calculates the table again without FORL, needs SciPy
#   4  it must refuse a copy of the table in which one temperature is wrong by 0.01 K
#   5  the older columns' tests: the solver of RC-33.67 finds what the first one found
#   6  scripts/plant/check_figures.py looks up every figure, constant and coefficient of this bead's four sources. PAPERS holds the sources, one file
#      for each id. Without PAPERS they are downloaded: a paper of 1.7 MB, another of 6.8 MB and two Python packages, all of them open
#   7  it must refuse a copy of the tables with one wrong temperature and one wrong coefficient
#   8  writes OUT/<host triple>/{test,second,older,figures}.txt and log.jsonl: a line for each check (ts, check, ok, seconds, counted), one for each number
#      of the plant (ts, number, forl, rival, plant, ok) and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if the forecast is good:
# that it misses the towers' temperatures is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_gas_plant.sh OUT [PAPERS]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, json, pathlib, re, shutil, subprocess, sys, tempfile, time

out, papers = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
plant = pathlib.Path("tests/fixtures/plant")
sources = ("sun-2023", "sotirova-2025", "chemicals-1.5.2", "thermo-0.6.1")
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def tests(*names):
    chosen = [word for name in names for word in ("--test", name)]
    return run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--no-fail-fast", *chosen, "--", "--nocapture", "--test-threads=1"])


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


table = (plant / "gas_plant_reference.tsv").read_text(encoding="utf-8").splitlines()
second = {line.split("\t")[0]: [float(x) if x != "-" else None for x in line.split("\t")[1:3]] for line in table[1:]}
assert table[0].split("\t")[1:3] == ["forecast", "rival"]


def numbers(lines):
    """What the test printed of the plant, beside the second calculation."""
    for line in lines:
        told = re.search(r"number (\w+) forl (\S+) rival (\S+) plant (\S+) miss", line)
        if told:
            pairs = zip(told.group(2, 3), second[told[1]])
            # Half of the last printed digit, and what the second calculation may be off.
            ok = all(abs(float(printed) - again) <= 0.005 + 1e-4 for printed, again in pairs)
            yield {"number": told[1], "forl": float(told[2]), "rival": float(told[3]), "plant": float(told[4]), "ok": ok}


done, seconds = tests("gas_plant")
(out / "test.txt").write_text(done.stdout)
printed = done.stdout.splitlines()
told = list(numbers(printed))
verdicts = [line.split("verdict ", 1)[1].split() for line in printed if "verdict " in line]
wanted = sum(None not in both for both in second.values())
good = done.returncode == 0 and len(told) == wanted and all(one["ok"] for one in told)
tell(1, "test", good, seconds, f"{len(told)} numbers, {len(verdicts)} verdicts", done.stderr)
at = next((i for i, line in enumerate(printed) if "number absorber_top forl " in line), None)
if at is not None:
    printed[at] = re.sub(r"forl (\S+)", lambda found: f"forl {float(found[1]) + 0.02:.2f}", printed[at])
wrong = [one["number"] for one in numbers(printed) if not one["ok"]]
tell(2, "test-fault", wrong == ["absorber_top"], 0.0, f"refused {wrong}")

# Not in isolated mode: the script takes the equation of state and the column from others beside it.
script = [sys.executable, "-B", "scripts/plant/gas_plant_reference.py", "--check"]
done, seconds = run(script)
(out / "second.txt").write_text(done.stdout)
tell(3, "second", done.returncode == 0, seconds, done.stdout.strip().replace("\n", "; "), done.stderr)
with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    row = next(i for i, line in enumerate(table) if line.startswith("stabilizer_top\t"))
    cells = table[row].split("\t")
    cells[1] = f"{float(cells[1]) + 0.01:.6f}"
    (folder / "table.tsv").write_text("\n".join([*table[:row], "\t".join(cells), *table[row + 1 :]]) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--table", str(folder / "table.tsv"), "forecast"])
    tell(4, "second-fault", done.returncode == 1 and "at stabilizer_top forecast" in done.stdout, seconds, done.stdout.strip().split("\n")[0], done.stderr)

    done, seconds = tests("light_column", "light_column_second", "light_column_reformer")
    (out / "older.txt").write_text(done.stdout)
    same = re.findall(r"verdict first-solver (\S+): (\S+) K and (\S+) in shares", done.stdout)
    tell(5, "older", done.returncode == 0 and len(same) == 4, seconds, "; ".join(f"{name} {kelvin} K {share}" for name, kelvin, share in same), done.stderr)

    def look(name, changes=()):
        """The figures' check over this bead's sources alone, in a copy of the tables."""
        root = folder / name
        shutil.copytree(plant, root / plant)
        (root / "scripts/plant").mkdir(parents=True)
        shutil.copy("scripts/plant/check_figures.py", root / "scripts/plant")
        rows = (plant / "sources.tsv").read_text(encoding="utf-8").splitlines(keepends=True)
        kept = [line for line in rows[1:] if line.split("\t")[0] in sources]
        assert len(kept) == len(sources)
        (root / plant / "sources.tsv").write_text("".join([rows[0], *kept]), encoding="utf-8")
        for file, old, new in changes:
            text = (root / plant / file).read_text(encoding="utf-8")
            assert text.count(old) == 1, old
            (root / plant / file).write_text(text.replace(old, new), encoding="utf-8")
        held = papers or str(folder / "papers")
        fetch = [] if papers else ["--fetch"]
        return run([sys.executable, "-I", str(root / "scripts/plant/check_figures.py"), "--papers", held, *fetch])

    done, seconds = look("right")
    (out / "figures.txt").write_text(done.stdout)
    last = (done.stdout.strip().splitlines() or [""])[-1]
    counts = [found[0] for found in (re.search(p, last) for p in (r"^\d+ of \d+ sources read", r"\d+ constants of hydrocarbons and gases", r"\d+ pairs of them", r"\d+ failures$")) if found]
    figures = sum(line.split("\t")[5] in sources for line in (plant / "figures.tsv").read_text(encoding="utf-8").splitlines()[1:])
    tell(6, "figures", done.returncode == 0 and len(counts) == 4, seconds, f"{figures} figures; " + "; ".join(counts), done.stdout + done.stderr)
    done, seconds = look(
        "wrong",
        [
            ("figures.tsv", "gas-plant/sun-2023\tindustrial_absorber_top\t33.7\t", "gas-plant/sun-2023\tindustrial_absorber_top\t33.9\t"),
            ("interactions.tsv", "\nethane\thydrogen sulfide\t0.0952\n", "\nethane\thydrogen sulfide\t0.0953\n"),
        ],
    )
    named = [line for line in done.stdout.splitlines() if "industrial_absorber_top" in line or "ethane" in line]
    tell(7, "figures-fault", done.returncode == 1 and len(named) == 2 and "2 failures" in done.stdout, seconds, "; ".join(named), done.stdout + done.stderr)

log += [{"ts": now(), **one} for one in told]
log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
for one in told:
    print(f"    {one['number']}: FORL {one['forl']}, without a column {one['rival']}, the plant {one['plant']}")
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
