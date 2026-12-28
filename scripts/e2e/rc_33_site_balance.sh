#!/usr/bin/env bash
# RC-33.89: the heat that crosses the refinery's border, and who warms what nobody warmed before. Takes about four minutes.
#
#   rc_33_site_balance.sh OUT [DAY]
#
#   1  the test site_balance: the balance of the usual hour, a kilowatt planted in each group, one end taken from each transfer, the deaerator, once with the
#      streams of a printed drawing, the exchangers.
#      compare_runs.py, which lists what moved when this was built, sees each fault that is planted in a file of eight rows
#   2  without FORL, needs SciPy: site_balance_reference.py works out every line and every exchanger of its table
#   3  it must refuse that table with one number wrong
#   4  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz), and scripts/plant/check_state.py closes its books, those
#      of the boilers' water, of the coils and of the border among them. What the trays of the two crude towers say of their heaters lies within 0.2 in 100 of
#      the network's word: more would hide in the cooling tower
#   5  site_balance_reference.py works out every line and every exchanger in all hours of that day, own_gas_reference.py the steam and three heaters' duties,
#      cooling_reference.py the tower, gas_machines_reference.py the machines with the cracker's blower, naphtha_treater_reference.py two more duties
#   6  it must refuse the first hour with a kilowatt more in one line, with an exchanger whose streams come nearer than 15 K, and with a reboiler that takes
#      0.1 in 100 too much, which opens no gap in the balance
#   7  a kilowatt in each group of rows, and one end of each transfer: the sum has to answer with that much
#   8  told, not judged: what other water for the boilers would do
#   9  writes OUT/<host triple>/{test,second,state,day,faults,beside}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted), one for
#      each verdict (ts, verdict, words) and one for each hour with every named part in MW (ts, hour, open_w, burnt_mw, named_mw)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. No plant judges any of this.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "usage: rc_33_site_balance.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import concurrent.futures, datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
# Several calculations run side by side, so each keeps to one core.
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1"}


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<22}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


CARGO = ["--locked", "-p", "forl-flowsheet"]
done, seconds = run(["cargo", "test", *CARGO, "--test", "site_balance", "--", "--nocapture", "--test-threads=1"])
(out / "test.txt").write_text(done.stdout)
judged = [line.split("verdict ", 1)[1] for line in done.stdout.splitlines() if "verdict " in line]
passed = sum(int(line.split(" passed")[0].split()[-1]) for line in done.stdout.splitlines() if line.startswith("test result: ok."))
tell(1, "test", done.returncode == 0 and passed == 7 and len(judged) == 4, seconds, f"{passed} tests; {judged[-1] if judged else 'no verdict'}", done.stdout + done.stderr)
done, seconds = run([sys.executable, "-I", "-B", "scripts/plant/compare_runs.py", "--self-test"])
tell(1, "compare", done.returncode == 0 and done.stdout.count('"ok": true') == 13, seconds, f"{done.stdout.count(chr(10))} pairs of files", done.stdout + done.stderr)

# Not in isolated mode: they take water, columns and records from others beside them.
script = lambda name: [sys.executable, "-B", f"scripts/plant/{name}_reference.py"]
beside = ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]


def changed(lines, start, change):
    """The lines with another value in the first line that begins so."""
    row = next(i for i, line in enumerate(lines) if line.startswith(start))
    cells = lines[row].split("\t")
    cells[3] = repr(change(float(cells[3])))
    return "\n".join([*lines[:row], "\t".join(cells), *lines[row + 1 :]]) + "\n"


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(5) as pool:
    folder = pathlib.Path(folder)
    lines = pathlib.Path("tests/fixtures/plant/site_balance_reference.tsv").read_text(encoding="utf-8").splitlines()
    (folder / "table.tsv").write_text(changed(lines, "came\tDEAERATOR\tmake_up\t", lambda value: value * 1.001), encoding="utf-8")
    second = pool.submit(run, [*script("site_balance"), "--check"])
    wrong = pool.submit(run, [*script("site_balance"), "--check", "--table", str(folder / "table.tsv")])

    day, made = folder / "day.tsv", 0.0
    if given:
        raw = pathlib.Path(given).read_bytes()
        day.write_bytes(gzip.decompress(raw) if given.endswith(".gz") else raw)
    else:
        began = time.monotonic()
        with open(day, "wb") as file:
            done = subprocess.run(["cargo", "run", "--release", *CARGO, "--example", "crude_state"], stdout=file, stderr=subprocess.PIPE)
        if done.returncode:
            print(done.stderr.decode()[-2000:], file=sys.stderr)
        made = round(time.monotonic() - began, 1)
    lines = day.read_text(encoding="utf-8").splitlines()
    # The first hour is enough to see that a fault is refused.
    first = [line for line in lines if line.startswith(("#", "time_s", "0\t"))]
    (folder / "kilowatt.tsv").write_text(changed(first, "0\tBORDER/out.cooling-tower\theat\t", lambda value: value + 3.6e6), encoding="utf-8")
    (folder / "nearer.tsv").write_text(changed(first, "0\tWARMTH/diesel-to-DEHEXANIZER-feed\theat_passed\t", lambda value: value * 1.01), encoding="utf-8")
    (folder / "reboiler.tsv").write_text(changed(first, "0\tGASPLANT/stabilizer.20\theat\t", lambda value: value * 1.001), encoding="utf-8")

    done, took = second.result()
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, took, last(done), done.stdout + done.stderr)
    done, took = wrong.result()
    tell(3, "fault", done.returncode == 1 and "from the table's" in done.stdout, took, last(done), done.stdout + done.stderr)

    whole = pool.submit(run, [sys.executable, "-B", "-I", "scripts/plant/check_state.py", str(day), *beside])
    hours = {name: pool.submit(run, [*script(name), "--day", str(day)]) for name in ("site_balance", "own_gas", "cooling", "gas_machines", "naphtha_treater")}
    done, took = whole.result()
    (out / "state.txt").write_text(done.stdout)
    rows = {row["check"]: row for row in map(json.loads, done.stdout.splitlines())}
    wanted = ("water", "warmth", "border")
    good = done.returncode == 0 and rows.keys() >= {*wanted, "heats"} and all(rows[name]["ok"] for name in wanted) and rows["heats"]["largest_gap"] <= 0.002
    counted = "; ".join(f"{name}: {rows[name]['balances']} balances, {rows[name]['largest_gap']:.1e}" for name in (*wanted, "heats")) if good else "books that do not close"
    tell(4, "state", good, round(made + took, 1), counted, done.stdout + done.stderr)

    texts = []
    for name, one in hours.items():
        done, took = one.result()
        texts.append(f"== {name}\n{done.stdout}")
        counted = next((line for line in done.stdout.splitlines() if line.startswith("24 hours")), "no result")
        tell(5, f"day-{name}", done.returncode == 0 and "holds" in done.stdout, took, counted, done.stdout + done.stderr)
    (out / "day.txt").write_text("\n".join(texts))
    # One line for each hour, with every named part by itself: they have different signs.
    pattern = re.compile(r"told hour (\d+): open by (\S+) W of (\S+) MW that burn; MW: (.*)")
    for hour, left, burnt, parts in pattern.findall(texts[0]):
        named = {name: float(value) for name, value in (part.rsplit(" ", 1) for part in parts.split(", "))}
        log.append({"ts": now(), "hour": int(hour), "open_w": float(left), "burnt_mw": float(burnt), "named_mw": named})
    told = sum("hour" in row for row in log)

    jobs = {name: pool.submit(run, [*script("site_balance"), "--day", str(folder / f"{name}.tsv"), "--hours", "1"]) for name in ("kilowatt", "nearer", "reboiler")}
    planted = pool.submit(run, [*script("site_balance"), "--faults", str(day)])
    other = pool.submit(run, [*script("site_balance"), "--beside", str(day)])
    for name, words in (("kilowatt", "hour 0: line:"), ("nearer", "hour 0: heat:"), ("reboiler", "hour 0: duty:")):
        done, took = jobs[name].result()
        found = next((line for line in done.stdout.splitlines() if line.startswith(words)), "accepted")
        tell(6, f"{name}-fault", done.returncode == 1 and found != "accepted", took, found, done.stdout + done.stderr)
    done, took = planted.result()
    (out / "faults.txt").write_text(done.stdout)
    tell(7, "ends", done.returncode == 0 and "17 faults, 0 not seen" in done.stdout, took, last(done), done.stdout + done.stderr)
    done, took = other.result()
    (out / "beside.txt").write_text(done.stdout)
    tell(8, "beside", done.returncode == 0 and done.stdout.count("told ") == 5, took, f"{done.stdout.count('told ')} waters", done.stdout + done.stderr)
    tell(9, "hours", told == 24, 0.0, f"{told} hours in the log")

log += [{"ts": now(), "verdict": words.split(" ", 1)[0], "words": words.split(" ", 1)[-1]} for words in judged]
print("\n".join(f"    {words}" for words in judged))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
