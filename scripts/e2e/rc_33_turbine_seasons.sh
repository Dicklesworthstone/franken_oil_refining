#!/usr/bin/env bash
# RC-33.81: a turbine and its condenser over a January and a July of a real power plant, foretold hour by hour. Takes about a minute.
#
#   rc_33_turbine_seasons.sh OUT
#
#   1  the test turbine_seasons gives both stamped forecasts again for the 116 hours of the excerpt, and its books close
#   2  scripts/plant/turbine_seasons_reference.py finds the 580 temperatures and 348 powers again without FORL, needs SciPy
#   3  it must refuse a copy of the table in which one temperature is wrong by 0.02 K
#   4  it must refuse a copy in which one power is wrong by 2 in 1,000
#   5  the programs that read the charts, joined the hours and judged are still the ones whose hashes the stamped rule names
#   6  writes OUT/<host triple>/{test,second}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted) and one for each number
#      (ts, number, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. The judgments over all 1,382 hours need the paper's own file:
# docs/twin.md has them, and scripts/plant/turbine_seasons/ the programs.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_turbine_seasons.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" <<'EOF'
import concurrent.futures, datetime, hashlib, json, os, pathlib, subprocess, sys, tempfile, time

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


# What the test must print: every temperature and power of the excerpt found again, and two books for each hour.
COUNTS = {"excerpt_temperatures": "580", "excerpt_powers": "348", "excerpt_books": "232"}
done, seconds = run(["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "turbine_seasons", "--", "--nocapture", "--test-threads=1"])
(out / "test.txt").write_text(done.stdout)
numbers = [line.split("number ", 1)[1].split() for line in done.stdout.splitlines() if "number " in line]
found = {words[0]: words[1] for words in numbers if words[0] in COUNTS}
tell(1, "test", done.returncode == 0 and found == COUNTS, seconds, " ".join(f"{name} {value}" for name, value in found.items()) or "nothing", done.stderr)

# Not in isolated mode: it takes the figures and the laws of water from others beside it.
script = [sys.executable, "-B", "scripts/plant/turbine_seasons_reference.py", "--check"]
last = lambda done: (done.stdout.strip().splitlines() or ["nothing"])[-1]
table = pathlib.Path("tests/fixtures/plant/turbine_seasons_forecast.tsv").read_text(encoding="utf-8").splitlines()


def planted(folder, name, change):
    """The table with one number of this column changed."""
    lines = list(table)
    head = next(i for i, line in enumerate(lines) if line.startswith("month\t"))
    column = lines[head].split("\t").index(name)
    cells = lines[head + 60].split("\t")
    cells[column] = f"{change(float(cells[column])):.4f}"
    lines[head + 60] = "\t".join(cells)
    path = pathlib.Path(folder) / f"{name}.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return [*script, "--table", str(path)]


with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(3) as pool:
    commands = [script, planted(folder, "steam_k", lambda x: x + 0.02), planted(folder, "power_w", lambda x: x * 1.002)]
    (second, took), *wrong = pool.map(run, commands)
(out / "second.txt").write_text(second.stdout)
tell(2, "second calculation", second.returncode == 0 and last(second) == "the forecast is found again", took, last(second), second.stdout + second.stderr)
for step, check, (done, seconds) in zip((3, 4), ("wrong temperature", "wrong power"), wrong):
    tell(step, check, done.returncode == 1 and last(done) == "NOT the same as the table", seconds, last(done), done.stdout + done.stderr)
NAMED = {
    "read_chart": "f41228282f4bfde6197101116bc47add73b789b9b8348a58539113bc81387ea4",
    "join_hours": "31f03cb4a1bfd3751a1a5619b9e63f4995e66a89e6d027937df587fddb082899",
    "judge": "28c7a32b15bc1a4139c10a306120a5413b703b09e2647bc53cfe06ecd4a582fa",
}
kept = [name for name, digest in NAMED.items() if hashlib.sha256(pathlib.Path(f"scripts/plant/turbine_seasons/{name}.py").read_bytes()).hexdigest() == digest]
tell(5, "stamped programs", kept == list(NAMED), 0.0, f"{len(kept)} of {len(NAMED)} as the rule names them")
log += [{"ts": now(), "number": words[0], "words": " ".join(words[1:])} for words in numbers]
print("\n".join("    " + " ".join(words) for words in numbers))
(out / "log.jsonl").write_text("".join(json.dumps(line) + "\n" for line in log))
sys.exit(failed)
EOF
