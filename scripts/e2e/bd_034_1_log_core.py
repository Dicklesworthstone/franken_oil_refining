"""The steps of scripts/e2e/bd_034_1_log_core.sh: PROGRAM SCRATCH OUT TRIPLE.

PROGRAM is the built example `log_core` of forl-store. Every call is a process of its own, and SCRATCH is a new folder
on a real disk. Writes OUT/e2e.jsonl, one line per step with the journal's head and MMR root before and after it, and
OUT/refusal.jsonl, one line per refusal; exits with the number of the first step that failed, or 0.
"""
import json
import pathlib
import shutil
import signal
import subprocess
import sys
import time

PROGRAM, SCRATCH, OUT, TRIPLE = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4]
SEGMENT = "journal.provisional"
RECORDS = 1000
MEGABYTES = 64
steps, refusals, store = [], [], {}


class Wrong(Exception):
    pass


def need(holds, what):
    if not holds:
        raise Wrong(what)


def call(*words):
    """Exit code and the lines of JSON that the program wrote."""
    done = subprocess.run([PROGRAM, *map(str, words)], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, [json.loads(line) for line in done.stdout.splitlines()]


def good(*words):
    code, lines = call(*words)
    need(code == 0, f"{words[0]} ended with {code}: {lines[-1:]}")
    return lines


def refused(step, trigger, code, exit_code, subcase, *words):
    got, lines = call(*words)
    said = lines[-1] if lines else {}
    refusals.append({"bead": "BD-034.1", "step": step, "trigger": trigger, **said})
    need((got, said.get("refused"), said.get("exit"), said.get("subcase")) == (exit_code, code, exit_code, subcase),
         f"{trigger}: exit {got}, said {said}; wanted {code}, exit {exit_code}, subcase {subcase!r}")
    return said["why"]


def folder(name, source=None):
    path = SCRATCH / name
    if source is None:
        path.mkdir()
    else:
        shutil.copytree(source, path)
    return path


def flip(path, at):
    held = bytearray(path.read_bytes())
    held[at] ^= 1
    path.chmod(0o600)
    path.write_bytes(held)
    return bytes(held)


def state(seen):
    """What identifies a journal, from the program's answer to `check`."""
    return {name: seen[name] for name in ("seq", "head", "mmr_root")}


def blobs(root):
    return sorted(p for p in (root / "cas").iterdir() if p.is_file() and not p.name.startswith("."))


def budgeted():
    # What may be left of a job that was not admitted or was stopped is a whole log, and in the first case an empty one.
    none = folder("no-budget")
    refused(1, "a writer that declares no budget", 919, 2, "", "fill", none, 10, "-")
    need(good("check", none)[-1]["seq"] == 0, "a job without a budget wrote something")
    small = folder("small-quota")
    refused(1, "a commit that the disk quota does not hold", 903, 4, "", "fill", small, RECORDS, 1)
    seen = good("check", small)[-1]
    written = sum(path.stat().st_size for path in small.rglob("*") if path.is_file())
    need(0 < seen["records"] < RECORDS and written <= 1 << 20 and seen["recovered"] == [], f"{written} bytes for one megabyte: {seen}")
    return {**seen, "written_bytes": written}


def filled():
    acks, root = [], folder("store")
    for records in (300, 300, RECORDS - 600):
        if acks:
            header = good("rotate", root)[-1]
            need((header["first_seq"], header["prev_last"]) == (acks[-1]["ack"] + 1, acks[-1]["head"]), f"another header: {header}")
        acks += good("fill", root, records, MEGABYTES)
    need([a["ack"] for a in acks] == list(range(1, RECORDS + 1)), "an acknowledgement is missing or out of order")
    seen = good("check", SCRATCH / "store")[-1]
    need((seen["records"], seen["seq"], seen["head"]) == (RECORDS, RECORDS, acks[-1]["head"]),
         f"the reopened journal is not the one acknowledged: {seen}")
    need(seen["recovered"] == [], "a journal that nobody damaged reports a recovery")
    held = blobs(SCRATCH / "store")
    need(len(held) == RECORDS // 4, f"{len(held)} blobs for {RECORDS // 4} bodies above the inline limit")
    need(len(list(root.glob(SEGMENT + "*"))) == 3, "the log does not have three segments")
    whole = folder("one-segment")
    good("fill", whole, RECORDS, MEGABYTES)
    need(good("check", whole)[-1] == seen, "the same records in one segment have another head or root")
    store.update(state(seen))
    return {**seen, "blobs": len(held)}


def damaged():
    whole = SCRATCH / "store"
    log = folder("flipped-log", whole)
    held = flip(log / SEGMENT, (log / SEGMENT).stat().st_size // 2)
    refused(3, "one bit of a record in the middle of the log", 505, 8, "mid_log_corruption", "check", log)
    need((log / SEGMENT).read_bytes() == held, "the refusal changed the damaged log")
    blob = folder("flipped-blob", whole)
    victim = blobs(blob)[0]
    flip(victim, victim.stat().st_size // 2)
    why = refused(3, "one bit of a blob", 505, 8, "", "check", blob)
    need(victim.name[:64] in why, f"the refusal does not name the blob: {why}")
    gone = folder("missing-blob", whole)
    victim = blobs(gone)[0]
    victim.unlink()
    why = refused(3, "a blob that is not there", 506, 5, "", "check", gone)
    need(victim.name[:64] in why, f"the refusal does not name the blob: {why}")
    middle, later = f"{SEGMENT}.000001", []
    for name, damage in (("short-segment", lambda path: path.write_bytes(path.read_bytes()[:-1])), ("other-header", lambda path: flip(path, 30))):
        copy = folder(name, whole)
        damage(copy / middle)
        held = (copy / middle).read_bytes()
        refused(3, name.replace("-", " "), 505, 8, "mid_log_corruption", "check", copy)
        need((copy / middle).read_bytes() == held, "the refusal changed the damaged segment")
        later.append(name)
    lost = folder("missing-segment", whole)
    (lost / middle).unlink()
    why = refused(3, "a segment that is not there", 506, 5, "", "check", lost)
    need(middle in why, f"the refusal does not name the segment: {why}")
    seen = good("check", whole)[-1]
    need(state(seen) == store, "damage to the copies reached the journal itself")
    return {**seen, "damaged_copies": 4 + len(later)}


def torn():
    copy = folder("torn-tail", SCRATCH / "store")
    files = sorted(copy.glob(SEGMENT + "*"))
    size = sum(path.stat().st_size for path in files)
    with open(files[-1], "r+b") as f:
        f.truncate(files[-1].stat().st_size - 7)
    seen = good("check", copy)[-1]
    need(seen["records"] == RECORDS - 1 and len(seen["recovered"]) == 1, f"no recovery of the torn record: {seen}")
    need(seen["recovered"][0]["seq"] == RECORDS, f"the recovery stands elsewhere: {seen}")
    need(good("check", copy)[-1] == seen, "a second opening recovers again")
    end = size - 7
    return {**seen, "cut_bytes": 7, "discarded_range": [end - seen["recovered"][0]["discarded_bytes"], end]}


def stale():
    copy = folder("stale-anchor", SCRATCH / "store")
    before = good("check", copy)[-1]
    good("append", copy, before["seq"], before["head"])
    refused(5, "an append on the head before the last one", 502, 6, "", "append", copy, before["seq"], before["head"])
    after = good("check", copy)[-1]
    need(after["seq"] == RECORDS + 1, f"the refused append left something: {after}")
    return after


def copied():
    whole = good("check", SCRATCH / "store")[-1]
    copy, back = folder("backup"), folder("restored")
    head = good("backup", SCRATCH / "store", copy)[-1]
    need((head["seq"], head["head"]) == (whole["seq"], whole["head"]), "the backup's head is another one")
    good("verify", copy, head["seq"], head["head"])
    good("restore", copy, back, head["seq"], head["head"])
    need(good("check", back)[-1] == whole, "the restored journal has another head, root or body")
    refused(6, "a backup verified against another head", 502, 6, "", "verify", copy, head["seq"], "0" * 64)
    lost = folder("backup-without-a-blob", copy)
    blobs(lost)[0].unlink()
    refused(6, "a backup that lacks a blob", 506, 5, "", "verify", lost, head["seq"], head["head"])
    return whole


def killed():
    """A writer killed with SIGKILL: every record whose acknowledgement got out is there afterwards, with its digest.
    What the interrupted puts left in the blob store goes with a sweep, and nothing else does."""
    root, acked, torn_tails = folder("killed"), {}, 0
    for turn in range(8):
        written = SCRATCH / f"killed-{turn}.jsonl"
        with open(written, "wb") as out:
            writer = subprocess.Popen([PROGRAM, "fill", str(root), "1000000", "4096"], stdout=out, stdin=subprocess.DEVNULL)
            end = time.monotonic() + 60
            while written.read_bytes().count(b"\n") < 20 + 13 * turn:
                need(writer.poll() is None and time.monotonic() < end, "the writer ended or stood still by itself")
                time.sleep(0.001)
            writer.send_signal(signal.SIGKILL)
            need(writer.wait() == -signal.SIGKILL, "the writer did not die of the signal")
        # The last line may be cut; a whole line was written after its record was acknowledged.
        for line in written.read_bytes().split(b"\n")[:-1]:
            ack = json.loads(line)
            acked[ack["ack"]] = ack["head"]
        seen = good("check", root)[-1]
        torn_tails = len(seen["recovered"])
        held = {row["seq"]: row["head"] for row in good("heads", root)}
        lost = [seq for seq, head in acked.items() if held.get(seq) != head]
        need(not lost, f"turn {turn}: acknowledged records {lost[:5]} are gone or changed")
    # Whether a kill hits a put before its blob has a name is chance, so one such file is laid down for certain.
    (root / "cas" / ".pending-0-0").write_bytes(b"half a blob")
    left, named = sorted((root / "cas").glob(".pending-*")), blobs(root)
    size = sum(path.stat().st_size for path in left)
    swept = good("sweep", root)[-1]
    need((swept["files"], swept["bytes"]) == (len(left), size), f"{len(left)} files of {size} bytes, swept {swept}")
    need(not list((root / "cas").glob(".pending-*")), "the sweep left a file of an interrupted put")
    need(blobs(root) == named, "the sweep took a whole blob")
    after = good("check", root)[-1]
    need((after["records"], after["sweeps"], after["seq"]) == (seen["records"], 1, seen["seq"] + 1),
         f"the sweep is not one more record: {after}")
    need(good("sweep", root)[-1]["files"] == 0 and good("check", root)[-1] == after, "a second sweep finds something")
    return {**after, "kills": 8, "acknowledged": len(acked), "torn_tails_recovered": torn_tails, "swept": swept}


failed = 0
for number, step in ((1, budgeted), (2, filled), (3, damaged), (4, torn), (5, stale), (6, copied), (7, killed)):
    began = time.time()
    row = {"bead": "BD-034.1", "test": "bd_034_1_log_core", "step": number, "name": step.__name__,
           "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(began)), "host": TRIPLE, "scope": "native",
           "input": None if step in (budgeted, filled, killed) else dict(store)}
    try:
        result = step()
        row |= {"exit": 0, "output": state(result), "result": result}
    except (Wrong, OSError, ValueError, KeyError, IndexError) as error:
        row |= {"exit": 8, "wrong": f"{type(error).__name__}: {error}"}
        failed = failed or number
        print(f"bd_034_1: step {number}: {error}", file=sys.stderr)
    row["refusals"] = [said.get("refused") for said in refusals if said["step"] == number]
    row["seconds"] = round(time.time() - began, 2)
    steps.append(row)
    print(f"step {number}, {step.__name__}: {'wrong' if row['exit'] else 'holds'}, {row['seconds']} s", flush=True)
    if number <= 2 and failed:
        break
for name, rows in (("e2e.jsonl", steps), ("refusal.jsonl", refusals)):
    (OUT / name).write_text("".join(json.dumps(row).replace(str(SCRATCH), "$SCRATCH") + "\n" for row in rows), encoding="utf-8")
sys.exit(failed)
