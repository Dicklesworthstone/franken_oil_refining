#!/usr/bin/env bash
# RC-33.64: how wide a crude tower is, by a flooding law and by a copy, against towers that stand. Takes a few minutes.
#
#   rc_33_tower_width.sh OUT [DAY]
#
#   1  the example crude_state writes a day of FORL's refinery, unless DAY names one (.tsv or .tsv.gz)
#   2  scripts/plant/tower_width_reference.py calculates every width again without FORL, needs SciPy, and must find the numbers of
#      tests/fixtures/plant/tower_width_reference.tsv within 1 mm, and the sizes that the day's header names
#   3  it must refuse a copy of that table in which one width is wrong by 2 mm
#   4  it must refuse the same day with a tower 2 mm wider
#   5  the test tower_width holds the judgments fast. Every width that it prints must stand in the table
#   6  that comparison must refuse the same output with one width wrong by 2 mm
#   7  the test plant_crude_width, which uses the same flooding law, still finds that ten printed figures give no width
#   8  the test plant_figures holds the table of printed figures to its form. That each figure stands on its page is checked by
#      scripts/plant/check_figures.py, which needs the papers
#   9  writes OUT/<host triple>/{second,test,older,figures}.txt and log.jsonl: a line for each check (ts, check, ok, seconds, counted), one for each width
#      (ts, tower, law, copy, real, second_law, second_copy, ok) and one for each verdict (ts, verdict, words)
#
# Exit 0 only if every step passes, otherwise the number of the first step that failed. It passes if the calculations agree, not if the law is good:
# that the law misses the towers is part of what the test holds fast.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_33_tower_width.sh OUT [DAY]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" -I - "$1/$TRIPLE" "${2:-}" <<'EOF'
import datetime, gzip, json, os, pathlib, re, subprocess, sys, tempfile, time

out, given = pathlib.Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
# Not in isolated mode: the script takes the tower and the law from two others beside it.
script = [sys.executable, "-B", "scripts/plant/tower_width_reference.py", "--check"]
now = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, failed = [], 0


def run(command):
    began = time.monotonic()
    done = subprocess.run(command, capture_output=True, text=True)
    return done, round(time.monotonic() - began, 1)


def test(crate, name):
    return run(["cargo", "test", "--locked", "-p", crate, "--test", name, "--", "--nocapture", "--test-threads=1"])


def tell(step, check, ok, seconds, counted, errors=""):
    global failed
    log.append({"ts": now(), "step": step, "check": check, "ok": ok, "seconds": seconds, "counted": counted})
    print(f"{step} {check:<14}{'ok' if ok else 'FAILED':<8}{counted}")
    if not ok:
        print(errors[-2000:], file=sys.stderr)
        failed = failed or step


table = pathlib.Path("tests/fixtures/plant/tower_width_reference.tsv").read_text(encoding="utf-8").splitlines()
second = {tuple(line.split("\t")[:2]): float(line.split("\t")[2]) for line in table[1:]}
with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    began, day = time.monotonic(), None
    if given:
        body = pathlib.Path(given).read_bytes()
        day = gzip.decompress(body) if given.endswith(".gz") else body
    elif subprocess.run(["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "crude_state"]).returncode == 0:
        example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_state")
        done = subprocess.run([example], capture_output=True)
        day = done.stdout if done.returncode == 0 else None
    tell(1, "day", day is not None, round(time.monotonic() - began, 1), f"{0 if day is None else day.count(10)} lines")
    if day is None:
        sys.exit(1)
    (folder / "day.tsv").write_bytes(day)
    done, seconds = run([*script, "--day", str(folder / "day.tsv")])
    (out / "second.txt").write_text(done.stdout)
    tell(2, "second", done.returncode == 0, seconds, done.stdout.strip().replace("\n", "; "), done.stderr)

    row = next(i for i, line in enumerate(table) if line.startswith("rijeka\tlaw\t"))
    case, quantity, value = table[row].split("\t")
    (folder / "table.tsv").write_text("\n".join([*table[:row], f"{case}\t{quantity}\t{float(value) + 0.002}", *table[row + 1 :]]) + "\n", encoding="utf-8")
    done, seconds = run([*script, "--day", str(folder / "day.tsv"), "--table", str(folder / "table.tsv")])
    tell(3, "second-fault", done.returncode == 1 and "at rijeka/law" in done.stdout, seconds, done.stdout.strip().split("\n")[0], done.stderr)

    lines = day.decode().split("\n")
    at = next(i for i, line in enumerate(lines) if line.startswith("# size\tTOWER\tdiameter\t"))
    cells = lines[at].split("\t")
    cells[3] = repr(float(cells[3]) + 0.002)
    lines[at] = "\t".join(cells)
    (folder / "day.tsv").write_text("\n".join(lines), encoding="utf-8")
    done, seconds = run([*script, "--day", str(folder / "day.tsv")])
    tell(4, "day-fault", done.returncode == 1 and "header, the largest gap 2.0e-03" in done.stdout, seconds, done.stdout.strip().split("\n")[-1], done.stderr)

    done, seconds = test("forl-flowsheet", "tower_width")
    (out / "test.txt").write_text(done.stdout)

    def widths(lines):
        for line in lines:
            found = re.search(r"number (\w+):width law (\S+) copy (\S+) real (\S+) m,", line)
            if found:
                law, copy, real = map(float, found.groups()[1:])
                again = [second[found[1], name] for name in ("law", "copy")]
                close = abs(law - again[0]) <= 0.0015 and abs(copy - again[1]) <= 0.0015
                yield {"tower": found[1], "law": law, "copy": copy, "real": real, "second_law": again[0], "second_copy": again[1], "ok": close}

    lines = done.stdout.splitlines()
    told = list(widths(lines))
    verdicts = [line.split("verdict ", 1)[1].split() for line in lines if "verdict " in line]
    good = done.returncode == 0 and len(told) == 3 and all(one["ok"] for one in told)
    tell(5, "test", good, seconds, f"{len(told)} towers, {len(verdicts)} verdicts", done.stderr)
    at = next((i for i, line in enumerate(lines) if "number pengerang:width law " in line), None)
    if at is not None:
        lines[at] = re.sub(r"copy (\S+)", lambda found: f"copy {float(found[1]) + 0.002:.3f}", lines[at])
    wrong = [one["tower"] for one in widths(lines) if not one["ok"]]
    tell(6, "test-fault", wrong == ["pengerang"], 0.0, f"refused {wrong}")

    done, seconds = test("forl-unitops", "plant_crude_width")
    (out / "older.txt").write_text(done.stdout)
    tell(7, "older", done.returncode == 0, seconds, " ".join(re.findall(r"\d+ passed", done.stdout)), done.stderr)
    done, seconds = test("forl-unitops", "plant_figures")
    (out / "figures.txt").write_text(done.stdout)
    tell(8, "figures", done.returncode == 0, seconds, " ".join(re.findall(r"\d+ passed", done.stdout)), done.stderr)

log += [{"ts": now(), **one} for one in told]
log += [{"ts": now(), "verdict": name, "words": " ".join(words)} for name, *words in verdicts]
for one in told:
    print(f"    {one['tower']}: law {one['law']}, copy {one['copy']}, real {one['real']} m")
print("\n".join("    " + " ".join(words) for words in verdicts))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
sys.exit(failed)
EOF
