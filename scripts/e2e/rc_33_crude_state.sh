#!/usr/bin/env bash
# RC-33.15: a crude tower tray by tray over a day, in one file for the 3D scene. Takes about a minute with the build.
#
#   rc_33_crude_state.sh OUT
#
#   1  builds the example `crude_tower_state` of forl-unitops in release mode
#   2  runs it twice; the two files must be the same bytes
#   3  scripts/plant/check_state.py reads the file without FORL: every balance of the tower and of each tray, the levels
#      against docs/twin.md, the printed figures against tests/fixtures/plant/figures.tsv
#   4  the same script must find one planted fault for each of its checks
#   5  scripts/plant/crude_width_reference.py --check: why the file has no width (RC-33.16). A second calculation without FORL, which needs
#      NumPy and SciPy, still gives the misses that the test compares
#   6  writes OUT/<host triple>/{crude_tower_state.tsv,log.jsonl}. The log has a line for each check with ts, check, ok and what was
#      counted, and the BLAKE3 digest of the file if b3sum is there
#
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_state.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" <<'EOF'
import json, os, pathlib, shutil, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_state: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "crude_tower_state"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_tower_state")

runs = [subprocess.Popen([example], stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(2)]
ended = [run.communicate() for run in runs]
for run, (_, errors) in zip(runs, ended):
    if run.returncode:
        fail(2, errors.decode()[-2000:])
if ended[0][0] != ended[1][0]:
    fail(2, "two runs differ")
state = out / "crude_tower_state.tsv"
state.write_bytes(ended[0][0])

checker = [sys.executable, "-I", "scripts/plant/check_state.py", str(state)]
checker += ["--levels", "docs/twin.md", "--figures", "tests/fixtures/plant/figures.tsv"]
log = []
for step, extra in ((3, []), (4, ["--self-test"])):
    done = subprocess.run(checker + extra, capture_output=True, text=True)
    log += [json.loads(line) for line in done.stdout.splitlines()]
    (out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
    if done.returncode:
        fail(step, done.stderr[-2000:] or [row for row in log if not row["ok"]])
again = [os.environ.get("PYTHON", "python3"), "scripts/plant/crude_width_reference.py", "--check"]
done = subprocess.run(again, capture_output=True, text=True)
log.append({"ts": log[-1]["ts"], "check": "no width", "ok": done.returncode == 0, "found": done.stdout.strip()})
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
if done.returncode:
    fail(5, done.stderr[-2000:])
if shutil.which("b3sum"):
    digest = subprocess.run(["b3sum", "--no-names", str(state)], capture_output=True, text=True).stdout.strip()
    log.append({"ts": log[-1]["ts"], "check": "digest", "ok": True, "blake3": digest, "bytes": state.stat().st_size})
    (out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))

for row in log:
    counted = {key: value for key, value in row.items() if key not in ("ts", "check", "ok", "at") and value != []}
    print(f"{row['check']:<10}{'ok' if row['ok'] else 'FAILED':<8}{counted}")
EOF
