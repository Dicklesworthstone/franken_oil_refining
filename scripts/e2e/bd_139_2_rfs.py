"""What bd_139_2_rfs.sh has to find in the answers of `rfs_account`, and the accounts, prices and pack that it makes. Exit 0 if all is there."""
import hashlib
import json
import re
import sys

NAMES = ["cellulosic", "biomass-based diesel", "advanced", "total"]
# All that may lie under the crate. None of them is a solver, and whatever else turns up there is refused, whatever its name is.
UNDER = {"forl-rulebook", "forl-types", "forl-qty", "fs-blake3", "fs-math", "fs-qty"}
GATE = {3: "three years with a fifth of old RINs, one deficit and its settlement", 4: "each limit refuses", 5: "one RIN is paid for once", 6: "the domain of a price"}


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_139_2: {said}")


def read(path):
    with open(path, encoding="utf-8") as text:
        return text.read()


def write(path, text):
    with open(path, "w", encoding="utf-8") as out:
        out.write(text)


def answers(path, step=None):
    rows = [json.loads(line) for line in read(path).splitlines()]
    demand(rows and rows[0]["step"] == "inputs", f"{path} does not begin with the digest of its input")
    return [row for row in rows if step in (None, row["step"])]


def ran(path):
    counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", read(path), re.M)
    demand(len(counts) == 2 and all(int(n) > 0 for n in counts), f"tests that ran: {counts}")


def settled(path):
    opened, closed = answers(path, "open"), answers(path, "close")
    demand([row["year"] for row in closed] == [2025, 2026, 2027], f"closed {[row['year'] for row in closed]}")
    owes = [[row["owes"][name] for name in NAMES] for row in opened]
    want = [["7100", "31500", "43100", "131300"], ["7900", "52400", "64200", "155000"], ["8500", "53700", "66100", "157800"]]
    demand(owes == [[f"{rins}.0000" for rins in year] for year in want], f"owes {owes}")
    demand(all(len(row["sources"]) >= 1 and all("FR" in one for one in row["sources"]) for row in opened), "a standard names no publication")
    short = [[row["short"][name] for name in NAMES] for row in closed]
    demand(short == [["0.0000"] * 4, ["100.0000", *["0.0000"] * 3], ["0.0000"] * 4], f"short {short}")
    # The hundred of 2026 are paid in two parts, and after the first fifty are left.
    left = [row["owes"]["cellulosic"] for row in answers(path, "retire")[-4:]]
    demand(left == ["50.0000", "50.0000", "50.0000", "0.0000"], f"left {left}")


def changed(source, target, old, new):
    text = read(source)
    demand(text.count(old) == 1, f"{old!r} stands there {text.count(old)} times")
    write(target, text.replace(old, new))


def one_too_old(source, target):
    changed(source, target, "retire RIN-2025-D6-1 31000 total\n", "retire RIN-2025-D6-1 31001 total\n")


def two_years_old(source, target):
    old = "retire RIN-2027-D6-1 91700 total\n"
    changed(source, target, old, "retire RIN-2025-D6-1 1 total\n" + old)


def short_again(source, target):
    changed(source, target, "retire RIN-2027-D3-1 50 cellulosic advanced total\n", "retire RIN-2027-D3-1 49 cellulosic advanced total\n")


def d7_both_ways(_source, target):
    write(target, "start 2026\nbuy RIN-2026-D7-1 10\nopen 100\nretire RIN-2026-D7-1 1 cellulosic advanced total\nretire RIN-2026-D7-1 1 diesel advanced total\n"
          "retire RIN-2026-D7-1 1 cellulosic diesel advanced total\n")


def refused(path, code, status, key, subcase, into):
    rows = answers(path)
    row = rows[-1]
    demand(row["step"] == "refused" and sum(one["step"] == "refused" for one in rows) == 1, f"ends with {row['step']}")
    got = (row["code"], row["exit"], row["key"], row["subcase"], row["raised_by"])
    want = (int(code), int(status), key, subcase or None, "forl-rulebook")
    demand(got == want, f"got {got}, want {want}")
    if int(code) == 704:
        demand("holds" in row["what"] and "owes" in row["what"], f"no state of the account: {row['what']}")
    else:
        # Nothing was reckoned with the price: neither the card was made nor a cost.
        demand([one["step"] for one in rows] == ["inputs", "refused"], f"{[one['step'] for one in rows]}")
    with open(into, "a", encoding="utf-8") as out:
        out.write(json.dumps(row) + "\n")


def toy_pack(source, target):
    pack = json.loads(read(source))
    share = {"cellulosic": "0.60", "biomass-based-diesel": "4.50", "advanced": "6.00", "total": "14.00"}
    kept = [row for row in pack["editions"] if row.get("retroactive_to") == "2026-01-01"]
    demand(len(kept) == 4, f"{len(kept)} standards for 2026")
    for row in kept:
        row["value"]["figure"] = share[row["param"]]
        row.update(document="COMPREHENSIVE_PLAN section 30.4, made up", paragraph="worked check", reading="made up")
    pack.update(name="Made-up standards of the plan's worked check", editions=kept)
    write(target, json.dumps(pack, indent=1) + "\n")


def prices(target, card):
    write(target, f"cost 2026 {card} - -\n")


def costs(path, nested, four):
    rows = answers(path, "cost")
    demand(len(rows) == 1 and rows[0]["proved"] is True, f"{rows}")
    got = (rows[0]["micro_usd_a_barrel"], rows[0]["four_times_micro_usd"])
    demand(got == (int(nested), int(four)), f"got {got}")


def tree(path):
    names = {line.split()[0] for line in read(path).splitlines() if line.strip()}
    demand("forl-rulebook" in names and len(names) > 2, f"no tree: {sorted(names)[:5]}")
    demand(names <= UNDER, f"more than may lie under the crate: {sorted(names - UNDER)}")


def sha256(path):
    with open(path, "rb") as data:
        return hashlib.sha256(data.read()).hexdigest()


def gate(steps, refusals, folder, into, *inputs):
    """One line for each arm of G-REG-05 that the script runs: its verdict, what went in, what came out, and the refusals that it met."""
    met = sorted({(row["code"], row["subcase"] or row["key"]) for row in map(json.loads, read(refusals).splitlines())})
    given = {path: sha256(path) for path in inputs}
    with open(into, "w", encoding="utf-8") as out:
        for row in map(json.loads, read(steps).splitlines()):
            if row["step"] in GATE:
                codes = [f"{code} {name}" for code, name in met if row["step"] in (4, 6) and (code == 704) == (row["step"] == 4)]
                record = {"ts_utc": row["ts_utc"], "bead": "BD-139.2", "gate": "G-REG-05", "arm": GATE[row["step"]], "scope": "M1", "verdict": row["verdict"], "exit": row["exit"],
                          "inputs_sha256": given, "output": row["output"], "output_sha256": sha256(f"{folder}/{row['output']}"), "refusals": codes, "host": row["host"],
                          "revision": row["revision"]}
                out.write(json.dumps(record) + "\n")


def digests(*paths):
    for path in paths:
        print(f"sha256:{sha256(path)}  {path}")


VERBS = [ran, settled, one_too_old, two_years_old, short_again, d7_both_ways, refused, toy_pack, prices, costs, tree, gate, digests]
{verb.__name__: verb for verb in VERBS}[sys.argv[1]](*sys.argv[2:])
