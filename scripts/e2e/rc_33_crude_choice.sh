#!/usr/bin/env bash
# RC-33.84: another crude in the same refinery, Merey mixed into Leona, and the rule of mixing against twelve measured blends. Takes about five minutes.
#
#   rc_33_crude_choice.sh OUT
#
#   1  the tests crude and crude_blends of forl-assay: how two crudes mix, and the forecast of the twelve blends
#   2  without FORL: crude_blends_reference.py finds the stamped forecast again and judges it (judgments 1 to 4)
#   3  it must refuse that forecast with one number wrong
#   4  the example crude_choice runs the mixtures from 0 to 1,000 thousandths of Merey at the eight settings of the month, built in release mode
#   5  crude_choice_reference.py judges that table: books within the range, refusals with a code beyond it (judgments 5 and 6)
#   6  it must refuse the table with one nanomole lost, and with a refusal that has no code
#   7  the test crude_choice: two mixtures beside the second calculation (judgment 7), Leona unchanged, and what is refused
#   8  without FORL, needs SciPy: crude_choice_reference.py calculates its own table again
#   9  it must refuse that table with one number 2 in 100,000 off
#  10  writes OUT/<host triple>/{assay,blends,choice.tsv,judged,choice,second}.txt and log.jsonl: a line for each check (ts, step, check, ok, seconds, counted)
#      and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree and everything is as it was judged.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_choice.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" <<'EOF'
import concurrent.futures, datetime, json, os, pathlib, re, subprocess, sys, tempfile, time

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0
# Several calculations run side by side, so each keeps to one core.
alone = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "VECLIB_MAXIMUM_THREADS": "1"}
PLANT = pathlib.Path("tests/fixtures/plant")


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True, env=alone)
    return done, round(time.monotonic() - began, 1)


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<18}{'ok' if ok else 'FAILED':<8}{counted}", flush=True)
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


def verdicts(text):
    """(number, words) of the lines that judge."""
    lines = [line.split("verdict ", 1)[1] for line in text.splitlines() if line.startswith("verdict ")]
    return [(line.split()[0], line) for line in lines]


held = lambda judged: {number: words.split()[1] for number, words in judged}
passed = lambda text: sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", text))
script = lambda name, *more: [sys.executable, "-B", f"scripts/plant/{name}_reference.py", *more]
said = lambda judged: ", ".join(f"{number} {word}" for number, word in sorted(held(judged).items()))


def wrong(path, row, column, change, folder):
    """A copy of a table with one cell changed."""
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    found = next(i for i, line in enumerate(lines) if row(line.rstrip("\n").split("\t")))
    cells = lines[found].rstrip("\n").split("\t")
    right, cells[column] = cells[column], change(cells[column])
    assert float(cells[column]) != float(right), f"{right} is still {right}: no fault was planted"
    lines[found] = "\t".join(cells) + "\n"
    copy = pathlib.Path(folder) / f"{len(list(pathlib.Path(folder).iterdir()))}_{path.name}"
    copy.write_text("".join(lines), encoding="utf-8")
    return str(copy)


AS_JUDGED = {"1": "fails", "2": "fails", "3": "fails", "4": "fails"}
with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
    # The slowest two start first and run beside everything else.
    second = pool.submit(run, script("crude_choice", "--check"))
    number = lambda cells: cells[0] == "350" and cells[1] == "SPLITTER.0" and float(cells[4]) > 1
    bad = wrong(PLANT / "crude_choice_reference.tsv", number, 4, lambda v: f"{float(v) * 1.00002:.7f}", folder)
    fault = pool.submit(run, script("crude_choice", "--check", "--table", bad))

    done, seconds = run(["cargo", "test", "--locked", "-p", "forl-assay", "--test", "crude", "--test", "crude_blends", "--", "--nocapture", "--test-threads=1"])
    (out / "assay.txt").write_text(done.stdout)
    tell(1, "test-assay", done.returncode == 0 and passed(done.stdout) == 6, seconds, f"{passed(done.stdout)} tests", done.stderr)

    done, seconds = run(script("crude_blends", "--check"))
    (out / "blends.txt").write_text(done.stdout)
    judged = verdicts(done.stdout)
    tell(2, "blends", done.returncode == 0 and held(judged) == AS_JUDGED, seconds, said(judged), done.stderr)

    row = lambda cells: cells[1:3] == ["forl", "yield_6"]
    copy = wrong(PLANT / "crude_blends_forecast.tsv", row, 3, lambda v: f"{float(v) + 0.001:.6f}", folder)
    done, seconds = run(script("crude_blends", "--check", "--stamped", copy))
    tell(3, "blends-fault", done.returncode != 0 and "another one" in done.stderr, seconds, done.stderr.strip()[-120:], done.stdout)

    build = ["cargo", "run", "--locked", "--release", "-p", "forl-flowsheet", "--example", "crude_choice", "--", "50"]
    done, seconds = run(build)
    table = out / "choice.tsv"
    table.write_text(done.stdout)
    tell(4, "choice", done.returncode == 0, seconds, f"{done.stdout.count(chr(10)) - 1} rows", done.stderr)

    done, seconds = run(script("crude_choice", "--judge", str(table)))
    (out / "judged.txt").write_text(done.stdout)
    judged += (found := verdicts(done.stdout))
    tell(5, "choice-judged", done.returncode == 0 and held(found) == {"5": "holds", "6": "holds"}, seconds, said(found), done.stdout + done.stderr)

    lost = wrong(table, lambda cells: cells[0] == "200" and cells[4] == "atoms_lost", 5, lambda _: "1", folder)
    silent = wrong(table, lambda cells: cells[0] == "500" and cells[4] == "refused", 5, lambda _: "0", folder)
    codes = [run(script("crude_choice", "--judge", copy))[0].returncode for copy in (lost, silent)]
    tell(6, "choice-faults", codes == [8, 8], 0, f"exit codes {codes}")

    done, seconds = run(["cargo", "test", "--locked", "--release", "-p", "forl-flowsheet", "--test", "crude_choice", "--", "--nocapture", "--test-threads=1"])
    (out / "choice.txt").write_text(done.stdout)
    found = [words for _, words in verdicts(done.stdout)]
    both = len(found) == 2 and all(words.startswith("second_calculation holds") for words in found)
    judged.append(("7", f"7 {'holds' if both else 'fails'} {'; '.join(found)}"))
    tell(7, "test-choice", done.returncode == 0 and passed(done.stdout) == 6 and both, seconds, f"{passed(done.stdout)} tests; {'; '.join(found)}", done.stderr)

    done, seconds = second.result()
    (out / "second.txt").write_text(done.stdout)
    tell(8, "second", done.returncode == 0, seconds, done.stdout.strip()[-120:], done.stderr)
    done, seconds = fault.result()
    tell(9, "second-fault", done.returncode != 0 and "differs" in done.stderr, seconds, done.stderr.strip()[-120:], done.stdout)

lines = log + [{"ts": now(), "verdict": number, "words": words} for number, words in judged]
(out / "log.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines), encoding="utf-8")
sys.exit(failed)
EOF
