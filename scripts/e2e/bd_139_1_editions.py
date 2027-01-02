"""What bd_139_1_editions.sh has to find in the answers of `rule_at`, and the two packs that it changes. Exit 0 if all is there."""
import hashlib
import json
import re
import sys


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_139_1: {said}")


def answers(path, kind=None):
    with open(path, encoding="utf-8") as lines:
        rows = [json.loads(line) for line in lines]
    demand(rows and rows[0]["answer"] == "inputs", f"{path} does not begin with the digests of the inputs")
    return [row for row in rows if kind in (None, row["answer"])]


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def governs(path, *needed):
    rows = answers(path, "governs")
    demand([row["what"] for row in rows] == list(needed), f"answers for {[row['what'] for row in rows]}")
    for row in rows:
        demand(all(row[k].strip() for k in ("edition", "document", "paragraph", "digest")), f"no source: {row}")
        demand(row["reading"] in ("Primary", "Secondary"), f"nobody read it: {row}")


def binds(path, waiver):
    rows = {row["edition"]: row for row in answers(path, "binds")}
    demand(waiver in rows, f"{waiver} is not among {sorted(rows)}")
    demand("29 June 2026" in rows[waiver]["document"], f"the letter is {rows[waiver]['document']}")
    # A figure such as an index binds nobody, and the shipping law is lifted for the day.
    demand(not any("FERC_INDEX" in name for name in rows), "an index binds")
    demand(any(row["what"].startswith("JONES_ACT/") for row in answers(path, "lifted")), "the shipping waiver is missing")


def refused(path, code, key, subcase, into):
    rows = answers(path, "refused")
    demand(len(rows) == 1, f"{len(rows)} refusals")
    row = rows[0]
    got = (row["code"], row["key"], row["subcase"], row["exit"], row["raised_by"])
    want = (int(code), key, subcase or None, 3, "forl-rulebook")
    demand(got == want, f"got {got}, want {want}")
    demand(subcase != "rule_edition" or "use the edition known then" in row["what"], f"no way out: {row['what']}")
    with open(into, "a", encoding="utf-8") as out:
        out.write(json.dumps(row) + "\n")


def load(path):
    with open(path, encoding="utf-8") as text:
        return json.load(text)


def without(source, program, target):
    pack = load(source)
    left = [row for row in pack["editions"] if row["program"] != program]
    demand(len(left) < len(pack["editions"]), f"no edition of {program}")
    pack["editions"] = left
    with open(target, "w", encoding="utf-8") as out:
        json.dump(pack, out)


def backwards(source, target):
    pack = load(source)
    pack["editions"].reverse()
    with open(target, "w", encoding="utf-8") as out:
        json.dump(pack, out)


def same(*paths):
    """The first line has the digests of the inputs, and a pack with its rows backwards is another file."""
    bodies = {json.dumps(answers(path)[1:]) for path in paths}
    demand(len(bodies) == 1, f"{len(bodies)} different answers")


def digests(*paths):
    for path in paths:
        with open(path, "rb") as content:
            print(f"sha256:{hashlib.sha256(content.read()).hexdigest()}  {path}")


if __name__ == "__main__":
    {f.__name__: f for f in (ran, governs, binds, refused, without, backwards, same, digests)}[sys.argv[1]](*sys.argv[2:])
