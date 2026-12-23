#!/usr/bin/env bash
# RC-33.29: a whole refinery's year as one network of lines, in one file for the 3D scene. Takes less than a minute with the build.
#
#   rc_33_whole_site.sh OUT
#
#   1  builds the example `whole_site` of forl-flowsheet in release mode
#   2  runs it twice; the two files must be the same bytes
#   3  scripts/plant/check_state.py reads the file without FORL: every box balances, every flow lies in its range, the levels against
#      docs/twin.md, the printed numbers against tests/fixtures/plant/figures.tsv
#   4  the same script must find one planted fault for each of its checks. With a single step, `order` can only fail along with `time`
#   5  scripts/plant/whole_site_reference.py --check: another solver finds the same misfits and ranges (needs NumPy and SciPy)
#   6  the test whole_site compares FORL's with them, takes each printed flow away in turn, and prints its numbers
#   7  writes OUT/<host triple>/{whole_site.tsv,test.txt,log.jsonl}. The log has a line for each check with ts, check, ok and what was
#      counted, one for each number of the test (ts, number, value), and the BLAKE3 digest of the file if b3sum is there
#
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy. It passes if the
# numbers agree, not if the refinery's drawing closes: that it does not is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_whole_site.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" <<'EOF'
import datetime, json, os, pathlib, shutil, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
log = []


def note(**row):
    ts = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    log.append({"ts": ts, **row})
    (out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))


def fail(step, why):
    note(check=f"step {step}", ok=False)
    print(f"rc_33_whole_site: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "whole_site"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/whole_site")

runs = [subprocess.Popen([example], stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(2)]
ended = [run.communicate() for run in runs]
for run, (_, errors) in zip(runs, ended):
    if run.returncode:
        fail(2, errors.decode()[-2000:])
if ended[0][0] != ended[1][0]:
    fail(2, "two runs differ")
state = out / "whole_site.tsv"
state.write_bytes(ended[0][0])

checker = [sys.executable, "-I", "scripts/plant/check_state.py", str(state)]
checker += ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv"]
for step, extra in ((3, []), (4, ["--self-test"])):
    done = subprocess.run(checker + extra, capture_output=True, text=True)
    rows = [json.loads(line) for line in done.stdout.splitlines()]
    for row in rows:
        note(**{key: value for key, value in row.items() if key != "ts"})
    if done.returncode or not rows:
        fail(step, done.stderr[-2000:] or [row for row in rows if not row["ok"]])

again = [os.environ.get("PYTHON", "python3"), "scripts/plant/whole_site_reference.py", "--check"]
done = subprocess.run(again, capture_output=True, text=True)
note(check="another solver", ok=done.returncode == 0, found=done.stdout.strip())
if done.returncode:
    fail(5, done.stderr[-2000:])

test = ["cargo", "test", "--locked", "-p", "forl-flowsheet", "--test", "whole_site", "--", "--nocapture", "--test-threads=1"]
done = subprocess.run(test, capture_output=True, text=True)
(out / "test.txt").write_text(done.stdout)
numbers = [line.split("number\t", 1)[1].split("\t") for line in done.stdout.splitlines() if "number\t" in line]
for name, value in numbers:
    note(number=name, value=float(value))
note(check="test", ok=done.returncode == 0 and bool(numbers), numbers=len(numbers))
if not log[-1]["ok"]:
    fail(6, done.stdout[-2000:] + done.stderr[-2000:])

if shutil.which("b3sum"):
    digest = subprocess.run(["b3sum", "--no-names", str(state)], capture_output=True, text=True).stdout.strip()
    note(check="digest", ok=True, blake3=digest, bytes=state.stat().st_size)

for row in log:
    if "check" in row:
        counted = {key: value for key, value in row.items() if key not in ("ts", "check", "ok", "at") and value != []}
        print(f"{row['check']:<15}{'ok' if row['ok'] else 'FAILED':<8}{counted}")
EOF
