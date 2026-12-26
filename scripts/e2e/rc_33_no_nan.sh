#!/usr/bin/env bash
# RC-33.76: no check of the digital twin takes a NaN for a small gap. Takes a few minutes, needs SciPy, builds nothing.
#
#   rc_33_no_nan.sh OUT [JOBS]
#
#   1  the two functions of scripts/plant/gaps.py give infinity for a NaN, wherever it stands, and for no numbers at all, and else what max gives
#   2  every scripts/plant/*_reference.py --check still agrees with its own true table
#   3  scripts/plant/check_planted.py puts nan in the first and in the last number of every table that a script keeps, and every script refuses it
#   4  the tool itself is no dead letter: with the mend taken out of one script, in a copy, it reports that script's plants as passed
#   5  the tables are the same to the byte as before
#   6  writes OUT/{true,planted,unmended}.txt and OUT/log.jsonl: a line for each check (ts, step, check, ok, seconds, counted)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_no_nan.sh OUT [JOBS]" >&2; exit 1; }
exec "${PYTHON:-python3}" -B - "$1" "${2:-8}" <<'EOF'
import concurrent.futures, datetime, hashlib, json, math, os, pathlib, shutil, subprocess, sys, tempfile, time

out, jobs = pathlib.Path(sys.argv[1]), int(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
SCRIPTS, TABLES = pathlib.Path("scripts/plant"), pathlib.Path("tests/fixtures/plant")
# Several scripts run side by side, so each keeps to one core.
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1", "PYTHONDONTWRITEBYTECODE": "1"}


def run(command, folder="."):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone, cwd=folder)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<10}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


tables = lambda: {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(TABLES.iterdir()) if path.is_file()}
before = tables()

sys.path.insert(0, str(SCRIPTS))
from gaps import greatest, sized

nan, inf = math.nan, math.inf
cases = [([nan, 1.0, 2.0], inf), ([1.0, nan, 2.0], inf), ([1.0, 2.0, nan], inf), ([nan], inf), ([], inf), ([0.5], 0.5), ([0.0, 0.0], 0.0), ([1.0, inf], inf), ([3.0, 1.0, 2.0], 3.0)]
wrong = [given for given, asked in cases if greatest(given) != asked or greatest(iter(given)) != asked or len(given) > 1 and greatest(*given) != asked]
wrong += [given for given, asked in ((nan, inf), (0.0, 0.0), (inf, inf), (2.5, 2.5)) if sized(given) != asked]
tell(1, "helper", not wrong, 0.0, f"{len(cases) + 4} cases, {len(wrong)} wrong", repr(wrong))

names = sorted(path.name for path in SCRIPTS.glob("*_reference.py") if path.name != "staged_reference.py")  # a module that keeps no table
with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
    began = time.monotonic()
    found = dict(zip(names, pool.map(lambda name: run([sys.executable, "-B", str(SCRIPTS / name), "--check"]), names)))
last = lambda done: (done.stdout.strip().splitlines() or done.stderr.strip().splitlines() or ["nothing"])[-1]
(out / "true.txt").write_text("".join(f"{name}\texit {done.returncode}\t{seconds} s\t{last(done)[:160]}\n" for name, (done, seconds) in found.items()))
bad = [name for name, (done, _) in found.items() if done.returncode != 0]
tell(2, "true", bool(names) and not bad, round(time.monotonic() - began, 1), f"{len(names)} scripts against their true tables, {len(bad)} refuse", " ".join(bad))

done, seconds = run([sys.executable, "-B", str(SCRIPTS / "check_planted.py"), "--jobs", str(jobs)])
(out / "planted.txt").write_text(done.stdout)
tell(3, "planted", done.returncode == 0, seconds, last(done), done.stdout + done.stderr)

# The way the pumps' check compared before RC-33.75 mended it.
NOW, ONCE = "or not abs(now[name] / kept[name] - 1) <= 1e-8]", "or abs(now[name] / kept[name] - 1) > 1e-8]"
with tempfile.TemporaryDirectory() as folder:
    for part in (SCRIPTS, TABLES):
        shutil.copytree(part, pathlib.Path(folder) / part, ignore=shutil.ignore_patterns("__pycache__"))
    script = pathlib.Path(folder) / SCRIPTS / "pumps_reference.py"
    text = script.read_text(encoding="utf-8")
    once = text.count(NOW) == 1
    script.write_text(text.replace(NOW, ONCE), encoding="utf-8")
    done, seconds = run([sys.executable, "-B", str(SCRIPTS / "check_planted.py"), "--jobs", "2", "pumps"], folder)
(out / "unmended.txt").write_text(done.stdout)
tell(4, "unmended", once and done.returncode == 1 and done.stdout.count("PASSED\tpumps\t") == 2, seconds, last(done), done.stdout + done.stderr)

after = tables()
moved = sorted(name for name in before.keys() | after.keys() if before.get(name) != after.get(name))
tell(5, "tables", bool(before) and not moved, 0.0, f"{len(before)} tables, {len(moved)} changed", " ".join(moved))

(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
