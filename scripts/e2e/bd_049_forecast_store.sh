#!/usr/bin/env bash
# BD-049 end to end: the registered forecasts of forecasts/wk0 go into a journal and come out of it, and their time stamps still hold. About a minute.
#
#   bd_049_forecast_store.sh OUT      OUT is a new folder
#
#   1  forecast_store migrates all of them into OUT/store, and a second time writes nothing
#   2  what it lists is what the Python ledger admitted: order, proven time, lead class, policy and count
#   3  `openssl ts -verify` accepts each token out of the journal for the body out of the journal, under the archived root
#   4  it accepts none of them for a body with one other byte
#      and whatever forl-ingest's own verifier accepts, openssl and the Python one accept too, over 200 changed tokens
#   5  a store with a damaged or a missing blob is refused, and so are forecasts with another number, order or token; what stood before them stays
#
# FORL_OPENSSL names another openssl. Any that has `ts` will do: the ledger's own admission asks for a pinned one, this is a check beside it.
# Writes OUT/log.jsonl, a line for each check. Exit: 0 all hold; 1 one does not; 2 usage.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
[ $# -eq 1 ] || { echo "usage: $0 OUT" >&2; exit 2; }
mkdir "$1" || exit 2
cargo build --locked -p forl-ingest --example forecast_store --example time_stamps || { echo "FAIL the program does not build"; exit 1; }
target=$(cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
exec python3 -I - "$target/debug/examples/forecast_store" "$1" <<'EOF'
import concurrent.futures, datetime, json, os, pathlib, shutil, subprocess, sys, time

PROGRAM, OUT = str(pathlib.Path(sys.argv[1]).resolve()), pathlib.Path(sys.argv[2])
WEEK0, OPENSSL = pathlib.Path("forecasts/wk0"), os.environ.get("FORL_OPENSSL", "openssl")
began, held = time.time(), []


def check(step, name, ok, told):
    held.append(ok)
    line = {"ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"), "step": step, "check": name, "ok": ok, "told": told}
    with open(OUT / "log.jsonl", "a", encoding="utf-8") as log:
        log.write(json.dumps(line) + "\n")
    print(f"{step} {name:22} {'ok' if ok else 'FAILED':7} {told}", flush=True)


def program(*words):
    done = subprocess.run([PROGRAM, *map(str, words)], capture_output=True, text=True, check=False)
    return done.returncode, done.stdout, done.stderr.strip()


def refused(name, code, *words):
    exit_code, _, said = program(*words)
    check(5, name, exit_code == 1 and said.startswith(f"{code} "), said[:150])


def forecasts(store):
    exit_code, text, said = program("list", store)
    if exit_code:
        raise SystemExit(f"FAIL list: {said}")
    return [line.split("\t") for line in text.splitlines()]


def microseconds(text):
    since = datetime.datetime.fromisoformat(text.replace("Z", "+00:00")) - datetime.datetime(1970, 1, 1, tzinfo=datetime.timezone.utc)
    return since // datetime.timedelta(microseconds=1)


def holds(token, body, name, when):
    """What openssl says about a token, at a moment when its certificate had to be good."""
    words = [OPENSSL, "ts", "-verify", "-in", token, "-data", body, "-CAfile", WEEK0 / "tsa" / name / "anchor.pem", "-attime", when]
    chain = WEEK0 / "receipts" / body.parent.name / f"{name}.chain.pem"
    if chain.is_file() and chain.stat().st_size:
        words += ["-untrusted", chain]
    done = subprocess.run([str(word) for word in words], capture_output=True, text=True, check=False)
    return done.returncode == 0 and "Verification: OK" in done.stdout + done.stderr


ids = [json.loads(line)["id"].removeprefix("blake3:") for line in open(WEEK0 / "ledger.jsonl", encoding="utf-8")]
store = OUT / "store"
exit_code, text, said = program("migrate", WEEK0, store)
check(1, "migrate", (exit_code, text) == (0, f"{len(ids)} written, 0 were there\n"), text.strip() or said)
exit_code, text, said = program("migrate", WEEK0, store)
check(1, "migrate again", (exit_code, text) == (0, f"0 written, {len(ids)} were there\n"), text.strip() or said)

rows, wrong = forecasts(store), []
for row in rows:
    theirs = json.load(open(WEEK0 / "admissions" / f"{row[1]}.json", encoding="utf-8"))
    ours = [int(row[3]) // 1000, row[4], row[5], row[6] == "true"]
    if ours != [microseconds(theirs["proven_commit_time"]), theirs["lead"], theirs["timestamp_policy"], theirs["counted"]]:
        wrong.append(row[1])
check(2, "as it was admitted", [row[1] for row in rows] == ids and not wrong, f"{len(rows)} forecasts in the ledger's order, {len(wrong)} differ")

exit_code, _, said = program("take", store, OUT / "taken", *ids)
if exit_code:
    raise SystemExit(f"FAIL take: {said}")


def tried(row):
    """A forecast out of the journal: do its files equal the archived ones, does each token hold, and does it refuse a changed body?"""
    folder = OUT / "taken" / row[1]
    body, when = folder / "body.json", int(row[3]) // 10**9
    names = sorted(path.stem for path in folder.glob("*.tsr"))
    changed = OUT / "changed" / row[1] / "body.json"
    changed.parent.mkdir(parents=True)
    data = bytearray(body.read_bytes())
    data[len(data) // 2] ^= 1
    changed.write_bytes(data)
    good = [holds(folder / f"{name}.tsr", body, name, when) for name in names]
    bad = [holds(folder / f"{name}.tsr", changed, name, when) for name in names]
    same = body.read_bytes() == (WEEK0 / "registrations" / f"{row[1]}.json").read_bytes()
    return names, same, good, bad


with concurrent.futures.ThreadPoolExecutor(8) as pool:
    taken = list(pool.map(tried, rows))
version = subprocess.run([OPENSSL, "version"], capture_output=True, text=True, check=False).stdout.split("(")[0].strip()
good, bad = [ok for one in taken for ok in one[2]], [ok for one in taken for ok in one[3]]
both = all(one[0] == ["digicert", "freetsa"] and one[1] for one in taken)
check(3, "tokens hold", both and len(good) == 2 * len(ids) and all(good), f"{sum(good)} of {len(good)} by {version}")
check(4, "none for other bytes", len(bad) == 2 * len(ids) and not any(bad), f"{sum(bad)} of {len(bad)} accepted")

compare = [sys.executable, "-B", "scripts/forecast/compare_time_stamp_verifiers.py", str(pathlib.Path(PROGRAM).with_name("time_stamps")), str(OUT / "changed_tokens"), "200"]
done = subprocess.run(compare, capture_output=True, text=True, check=False)
check(4, "three verifiers", done.returncode == 0, (done.stdout.splitlines() or [done.stderr[-150:]])[-1 if done.returncode else 0])

# The largest blob is a registration's record. Each fault goes into a copy.
blob = max((path for path in (store / "cas").iterdir() if path.is_file()), key=lambda path: path.stat().st_size).name
for name, code in (("damaged blob", 505), ("missing blob", 506)):
    copy = OUT / name.replace(" ", "_")
    shutil.copytree(store, copy)
    if code == 505:
        data = bytearray((copy / "cas" / blob).read_bytes())
        data[len(data) // 2] ^= 1
        (copy / "cas" / blob).write_bytes(data)
    else:
        (copy / "cas" / blob).rename(copy / "held")
    refused(name, code, "list", copy)

FIFTH, SIXTH = ids[4], ids[5]


def other_number(folder):
    body = folder / "registrations" / f"{SIXTH}.json"
    text = body.read_text(encoding="utf-8")
    value = json.loads(text)["dist"]["values"][0]
    body.write_text(text.replace(f'"{value}"', f'"{value}1"', 1), encoding="utf-8")


def other_order(folder):
    ledger = folder / "ledger.jsonl"
    lines = ledger.read_text(encoding="utf-8").splitlines(keepends=True)
    lines[5], lines[6] = lines[6], lines[5]
    ledger.write_text("".join(lines), encoding="utf-8")


def other_token(folder):
    shutil.copyfile(folder / "receipts" / FIFTH / "freetsa.tsr", folder / "receipts" / SIXTH / "freetsa.tsr")


for name, plant in (("another number", other_number), ("another order", other_order), ("another token", other_token)):
    folder = OUT / name.replace(" ", "_")
    shutil.copytree(WEEK0, folder / "wk0")
    plant(folder / "wk0")
    refused(name, 902, "migrate", folder / "wk0", folder / "store")
    left = [row[1] for row in forecasts(folder / "store")]
    check(5, "what stood before it", left == ids[:5], f"{len(left)} forecasts, as they were")

print(f"{'PASS' if all(held) else 'FAIL'} {sum(held)} of {len(held)} checks in {time.time() - began:.0f} s")
sys.exit(not all(held))
EOF
