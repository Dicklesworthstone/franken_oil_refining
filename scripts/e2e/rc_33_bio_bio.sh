#!/usr/bin/env bash
# RC-33.69: FORL's columns held against ENAP's gas plant at Bío Bío in Chile, as designed and on a day of operation. Takes about two minutes.
#
#   rc_33_bio_bio.sh OUT [PAPERS]
#
#   1  the test gas_plant_bio_bio holds the judgments fast. What it prints of the design and of the day must be what the second calculation's table
#      tests/fixtures/plant/bio_bio_reference.tsv has, as near as the last printed digit
#   2  that comparison must refuse the same output with one temperature wrong by 0.02 K
#   3  scripts/plant/bio_bio_reference.py calculates the table again without FORL, needs SciPy
#   4  it must refuse a copy of the table in which one temperature is wrong by 0.01 K
#   5  scripts/plant/check_figures.py looks up every figure of this bead's two sources. PAPERS holds the sources, one file for each id. Without PAPERS they
#      are downloaded: two theses, of 1.8 and 19.1 MB
#   6  it must refuse a copy of the figures with one wrong temperature
#   7  bio_bio_reference.py --flows calculates tests/fixtures/plant/bio_bio_flows.tsv again from the first of them, needs pdftotext
#   8  it must refuse a copy of the flows in which one is wrong by 1 part in 100,000
#   9  writes OUT/<host triple>/{test,second,figures,flows}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted), one for each
#      number of the plant (ts, case, number, forl, second, ok) and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if the forecast is good:
# that it misses the day's fuel gas is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_bio_bio.sh OUT [PAPERS]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, json, pathlib, re, shutil, subprocess, sys, tempfile, time

out, papers = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
plant, scripts = pathlib.Path("tests/fixtures/plant"), pathlib.Path("scripts/plant")
sources = ("farina-udec", "pashikanti-2011")
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


table = (plant / "bio_bio_reference.tsv").read_text(encoding="utf-8").splitlines()
assert table[0].split("\t")[1:3] == ["design", "day"]
second = {}
for line in table[1:]:
    name, *cells = line.split("\t")
    second |= {(case, name): float(cell) for case, cell in zip(("design", "day"), cells) if cell != "-"}


def numbers(lines):
    """What the test printed of the plant, beside the second calculation."""
    for line in lines:
        told = re.search(r"number (design|day) (\w+) forl (-?\d+(?:\.(\d+))?) ", line)
        if told and told.group(1, 2) in second:
            again = second[told.group(1, 2)]
            # Half of the last printed digit, and what the second calculation may be off.
            ok = abs(float(told[3]) - again) <= 0.5 * 10.0 ** -len(told[4] or "") + 1e-4
            yield {"case": told[1], "number": told[2], "forl": float(told[3]), "second": again, "ok": ok}


test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--no-fail-fast", "--test", "gas_plant_bio_bio", "--", "--nocapture", "--test-threads=1"]
done, seconds = run(test)
(out / "test.txt").write_text(done.stdout)
printed = done.stdout.splitlines()
told = list(numbers(printed))
verdicts = [line.split("verdict ", 1)[1].split() for line in printed if "verdict " in line]
good = done.returncode == 0 and len(told) == 33 and len(verdicts) == 8 and all(one["ok"] for one in told)
tell(1, "test", good, seconds, f"{len(told)} numbers, {len(verdicts)} verdicts", done.stderr)
at = next((i for i, line in enumerate(printed) if "number day stripper_gas_temperature forl " in line), None)
if at is not None:
    printed[at] = re.sub(r"forl (\S+)", lambda found: f"forl {float(found[1]) + 0.02:.2f}", printed[at])
wrong = [f"{one['case']} {one['number']}" for one in numbers(printed) if not one["ok"]]
tell(2, "test-fault", wrong == ["day stripper_gas_temperature"], 0.0, f"refused {wrong}")

# Not in isolated mode: the script takes the equation of state and the column from others beside it.
script = [sys.executable, "-B", str(scripts / "bio_bio_reference.py")]
done, seconds = run([*script, "--check"])
(out / "second.txt").write_text(done.stdout)
tell(3, "second", done.returncode == 0, seconds, done.stdout.strip(), done.stderr)
with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    row = next(i for i, line in enumerate(table) if line.startswith("absorber_gas_temperature\t"))
    cells = table[row].split("\t")
    cells[1] = f"{float(cells[1]) + 0.01:.6f}"
    (folder / "table.tsv").write_text("\n".join([*table[:row], "\t".join(cells), *table[row + 1 :]]) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--check", "--table", str(folder / "table.tsv"), "design"])
    tell(4, "second-fault", done.returncode == 1 and "at absorber_gas_temperature design" in done.stdout, seconds, done.stdout.strip(), done.stderr)

    held = papers or str(folder / "papers")

    def copied(name, file, old, new, kept=None):
        """A copy of the tables and scripts with one wrong cell, and of the sources only those that are KEPT."""
        root = folder / name
        shutil.copytree(plant, root / plant)
        shutil.copytree(scripts, root / scripts, ignore=shutil.ignore_patterns("__pycache__"))
        if kept:
            rows = (plant / "sources.tsv").read_text(encoding="utf-8").splitlines(keepends=True)
            rows = [rows[0], *(line for line in rows[1:] if line.split("\t")[0] in kept)]
            assert len(rows) == len(kept) + 1
            (root / plant / "sources.tsv").write_text("".join(rows), encoding="utf-8")
        text = (root / plant / file).read_text(encoding="utf-8")
        assert text.count(old) == 1, old
        (root / plant / file).write_text(text.replace(old, new), encoding="utf-8")
        return root

    def look(root):
        fetch = [] if papers else ["--fetch"]
        return run([sys.executable, "-I", str(root / scripts / "check_figures.py"), "--papers", held, *fetch])

    right = "gas-plant/bio-bio-day\tstripper_gas_temperature\t55,2\t"
    done, seconds = look(copied("right", "figures.tsv", right, right, sources))
    (out / "figures.txt").write_text(done.stdout)
    last = (done.stdout.strip().splitlines() or [""])[-1]
    figures = [line.split("\t") for line in (plant / "figures.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    count = sum(line[5] in sources for line in figures)
    own = sum(line[0].startswith("gas-plant/bio-bio-") or line[0] == "gas-plant/ideal-stages" for line in figures)
    tell(5, "figures", done.returncode == 0 and last.endswith(" 0 failures"), seconds, f"{own} figures of this bead among {count}; {last}", done.stdout + done.stderr)
    done, seconds = look(copied("wrong", "figures.tsv", right, right.replace("55,2", "52,5"), sources))
    named = [line for line in done.stdout.splitlines() if "stripper_gas_temperature" in line]
    tell(6, "figures-fault", done.returncode == 1 and len(named) == 1 and "1 failures" in done.stdout, seconds, "; ".join(named), done.stdout + done.stderr)

    thesis = str(pathlib.Path(held) / "farina-udec")
    done, seconds = run([*script, "--flows", thesis])
    (out / "flows.txt").write_text(done.stdout)
    tell(7, "flows", done.returncode == 0, seconds, done.stdout.strip().replace("\n", "; "), done.stderr)
    flow = "design\tfresh\tethylene\t-\t-\t45.0544580\n"
    root = copied("flow", "bio_bio_flows.tsv", flow, flow.replace("45.0544580", "45.0549085"))
    done, seconds = run([sys.executable, "-B", str(root / scripts / "bio_bio_reference.py"), "--flows", thesis])
    tell(8, "flows-fault", done.returncode == 1 and "largest difference 1.0e-05" in done.stdout, seconds, done.stdout.strip().split("\n")[0], done.stderr)

log += [{"ts": now(), **one} for one in told]
log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
