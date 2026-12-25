#!/usr/bin/env bash
# RC-33.71: what five of FORL's units burn for a tonne of feed, beside a design house's numbers, Detroit's and Taranto's. Takes a few minutes.
#
#   rc_33_design_house.sh OUT
#
#   1  the test heaters_design_house calculates the five numbers and both rivals and holds the judgments fast
#   2  from the numbers that it prints and the five in tests/fixtures/plant/figures.tsv this script judges again, and must come to the same words
#   3  that comparison must refuse the same output beside a figure that is 10 in 100 larger
#   4  scripts/plant/design_house_reference.py calculates the five numbers of a day's first hour again without FORL, needs SciPy
#   5  it must refuse a copy of its table in which one number is wrong by 1 in 10^5
#   6  writes OUT/<host triple>/{test,second}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each verdict
#      (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if FORL is near: the
# judge is a design house's database and no measurement, and what FORL misses is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_design_house.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" <<'EOF'
import concurrent.futures, csv, datetime, json, math, os, pathlib, re, subprocess, sys, tempfile, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
FIGURES = {"crude unit": "crude_unit", "vacuum unit": "vacuum_unit", "reformer": "reformer", "gas oil hydrotreater": "gas_oil_hydrotreater", "coker": "coker"}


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


def judged(text, printed):
    """The words of the first three verdicts, from the lines `forecast UNIT: ...` and the printed figures."""
    line = r"forecast (.+): ([\d.]+) Gcal for a tonne of ([\d.]+) t/h; Detroit ([\d.]+); Taranto (\S+)"
    rows = {m[1]: [float(m[2]), float(m[4]), None if m[5] == "has" else float(m[5]), float(m[3])] for m in re.finditer(line, text)}
    if rows.keys() != printed.keys():
        return ["the test names other units"]

    def rms(which, units):
        misses = [rows[u][which] / printed[u] - 1 for u in units]
        return 100 * math.sqrt(sum(m * m for m in misses) / len(misses))

    # A zero in the report is no number, and the rule leaves that unit out.
    units = [u for u in FIGURES if printed[u] > 0]
    left = [u for u in FIGURES if u not in units]
    share = rows["vacuum unit"][3] / rows["crude unit"][3]
    both = lambda of: of("crude unit") + share * of("vacuum unit")
    real, forl, detroit = (both(of) for of in (printed.get, lambda u: rows[u][0], lambda u: rows[u][1]))
    alone = "Detroit" if abs(math.log(forl / real)) < abs(math.log(detroit / real)) else "FORL"
    ours, far, italian = (rms(which, units) for which in range(3))
    return [
        f"near {'holds' if ours <= 25 else 'fails'} {ours:.1f} without {', '.join(left)}",
        f"copies {'holds' if ours < min(far, italian) else 'fails'} {far:.1f} {ours:.1f} {italian:.1f}",
        f"alone {alone} {real:.4f} {forl:.4f} {detroit:.4f}",
    ]


def same(mine, theirs):
    """The words must be the same, and the numbers within one unit of the last printed digit, because the lines above are rounded."""
    for a, b in zip(mine, theirs, strict=True):
        a, b = a.split(), b.split()
        if len(a) != len(b):
            return False
        for x, y in zip(a, b):
            try:
                if abs(float(x) - float(y)) > (0.11 if "." in x and len(x.split(".")[1]) == 1 else 0.00021):
                    return False
            except ValueError:
                if x != y:
                    return False
    return True


# Not in isolated mode: the script takes the fires from another one beside it.
script = [sys.executable, "-B", "scripts/plant/design_house_reference.py", "--check"]
with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(3) as pool:
    lines = pathlib.Path("tests/fixtures/plant/design_house_reference.tsv").read_text(encoding="utf-8").splitlines()
    cells = lines[3].split("\t")
    lines[3] = "\t".join([*cells[:2], repr(float(cells[2]) * (1 + 1e-5))])
    wrong = pathlib.Path(folder) / "table.tsv"
    wrong.write_text("\n".join(lines) + "\n", encoding="utf-8")
    second, fault = pool.submit(run, script), pool.submit(run, [*script, "--table", str(wrong)])
    test = pool.submit(run, ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "heaters_design_house", "--", "--nocapture", "--test-threads=1"])

    done, seconds = test.result()
    (out / "test.txt").write_text(done.stdout)
    verdicts = [line.split("verdict ", 1)[1] for line in done.stdout.splitlines() if "verdict " in line]
    words = {v.split()[0]: v for v in verdicts}
    numbers = sum("number " in line for line in done.stdout.splitlines())
    good = done.returncode == 0 and sorted(words) == ["alone", "copies", "near", "second"] and numbers == 5
    tell(1, "test", good, seconds, f"{numbers} numbers compared, verdicts on {', '.join(sorted(words))}", done.stderr)

    with open("tests/fixtures/plant/figures.tsv", encoding="utf-8", newline="") as text:
        figures = {(r["case"], r["quantity"]): r["printed"] for r in csv.DictReader(text, delimiter="\t", quoting=csv.QUOTE_NONE)}
    printed = {unit: float(figures["heaters/recap", name]) for unit, name in FIGURES.items()}
    theirs = [words.get(name, name) for name in ("near", "copies", "alone")]
    mine = judged(done.stdout, printed)
    tell(2, "again", same(mine, theirs), 0.0, "; ".join(mine), f"{mine}\n{theirs}")
    wrong = judged(done.stdout, printed | {"reformer": 1.1 * printed["reformer"]})
    tell(3, "again-fault", not same(wrong, theirs), 0.0, "; ".join(wrong), "a wrong figure went unnoticed")

    done, seconds = second.result()
    (out / "second.txt").write_text(done.stdout)
    tell(4, "second", done.returncode == 0, seconds, done.stdout.strip(), done.stdout + done.stderr)
    done, seconds = fault.result()
    tell(5, "second-fault", done.returncode == 1 and "1.0e-05" in done.stdout, seconds, done.stdout.strip(), done.stdout + done.stderr)

log += [{"ts": now(), "verdict": v.split()[0], "words": " ".join(v.split()[1:])} for v in verdicts]
(out / "log.jsonl").write_text("".join(json.dumps(line) + "\n" for line in log), encoding="utf-8")
sys.exit(failed)
EOF
