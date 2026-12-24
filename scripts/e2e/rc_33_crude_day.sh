#!/usr/bin/env bash
# RC-33.62: a day of the refinery that starts from crude, in one file for the 3D scene. Takes a few minutes with the build.
#
#   rc_33_crude_day.sh OUT
#
#   1  builds the example `crude_state` of forl-flowsheet in release mode
#   2  runs it twice; the two files must be the same bytes
#   3  scripts/plant/check_state.py reads the file without FORL: every balance of the refinery in exact arithmetic, kilograms and heat over every tray of
#      both towers, the levels against docs/twin.md, the printed figures and the cracker's dated runs against tests/fixtures/plant
#   4  the same script must find one planted fault for each of its checks
#   5  writes OUT/<host triple>/{crude_state.tsv.gz,log.jsonl}. The log has a line for each check with ts, check, ok and what was counted, and the SHA-256
#      digest of the file before it was packed
#
# Exit 0 only if every step passes, otherwise the number of the failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_day.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" <<'EOF'
import gzip, hashlib, json, os, pathlib, subprocess, sys, tempfile

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_day: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "crude_state"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_state")

runs = [subprocess.Popen([example], stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(2)]
ended = [run.communicate() for run in runs]
for run, (_, errors) in zip(runs, ended):
    if run.returncode:
        fail(2, errors.decode()[-2000:])
if ended[0][0] != ended[1][0]:
    fail(2, "two runs differ")
body = ended[0][0]
(out / "crude_state.tsv.gz").write_bytes(gzip.compress(body, mtime=0))

log = []
with tempfile.TemporaryDirectory() as folder:
    state = pathlib.Path(folder) / "crude_state.tsv"
    state.write_bytes(body)
    checker = [sys.executable, "-I", "scripts/plant/check_state.py", str(state), "--levels", "docs/twin.md"]
    checker += ["--figures", "tests/fixtures/plant/figures.tsv", "--tables", "tests/fixtures/plant"]
    for step, extra in ((3, []), (4, ["--self-test"])):
        done = subprocess.run(checker + extra, capture_output=True, text=True)
        log += [json.loads(line) for line in done.stdout.splitlines()]
        (out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
        if done.returncode:
            fail(step, done.stderr[-2000:] or [row for row in log if not row["ok"]])
log.append({"ts": log[-1]["ts"], "check": "digest", "ok": True, "sha256": hashlib.sha256(body).hexdigest(), "bytes": len(body)})
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))

for row in log:
    counted = {key: value for key, value in row.items() if key not in ("ts", "check", "ok", "at") and value != []}
    print(f"{row['check']:<10}{'ok' if row['ok'] else 'FAILED':<8}{counted}")
EOF
