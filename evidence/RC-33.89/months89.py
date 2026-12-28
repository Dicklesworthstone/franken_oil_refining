"""Judgment 5 of RC-33.89, its months: do the managers earn the same, and are the proofs the same?

Usage: months89.py OLD_FOLDER NEW_FOLDER. Both hold what refinery_month printed for the same hundred months: 2001.jsonl, 2026.jsonl, 2051.jsonl, 2076.jsonl and
hundred_proofs.jsonl. Every line and every field must stand in both. Only the fields named here may move: power, and the digest of a world. Exit 0 if so.
"""

import collections
import json
import pathlib
import sys

MONTHS = ("2001.jsonl", "2026.jsonl", "2051.jsonl", "2076.jsonl")
PROOFS = "hundred_proofs.jsonl"
MAY_MOVE = {"least_power_left_mw", "power_left_mw", "world"}
MONEY = ("_usd", "_cents")


def flat(value, path=()):
    """Every number and text of a line, by the names that lead to it."""
    if isinstance(value, dict):
        for name, inner in value.items():
            yield from flat(inner, (*path, name))
    elif isinstance(value, list):
        yield (*path, "length"), len(value)
        for place, inner in enumerate(value):
            yield from flat(inner, (*path, place))
    else:
        yield path, value


def read(path):
    """The fields of each line. The last line is a text that names the lane."""
    lines = path.read_text(encoding="utf-8").splitlines()
    return [dict(flat(json.loads(line))) if line.startswith("{") else {("text",): line} for line in lines]


def main(old, new):
    old, new, wrong = pathlib.Path(old), pathlib.Path(new), []
    for names in (MONTHS, (PROOFS,)):
        lines = fields = money = 0
        moved = collections.Counter()
        managers, months = set(), set()
        for name in names:
            before, now = read(old / name), read(new / name)
            if len(before) != len(now):
                wrong.append(f"{name}: {len(before)} lines and {len(now)}")
                continue
            for place, (a, b) in enumerate(zip(before, now)):
                lines += 1
                if a.keys() != b.keys():
                    wrong.append(f"{name}, line {place + 1}: other fields, {sorted(map(str, a.keys() ^ b.keys()))[:4]}")
                    continue
                managers |= {a[key] for key in a if key == ("manager",)}
                months |= {a[key] for key in a if key in (("month",), ("proof",))}
                for key in a:
                    fields += 1
                    named = [str(part) for part in key if isinstance(part, str)]
                    money += named[-1].endswith(MONEY)
                    if a[key] != b[key]:
                        moved[named[-1]] += 1
                        if named[-1] not in MAY_MOVE:
                            wrong.append(f"{name}, line {place + 1}: {'.'.join(map(str, key))} was {str(a[key])[:60]} and is {str(b[key])[:60]}")
        print(f"{', '.join(names)}: {lines} lines, {len(months)} months, managers: {', '.join(sorted(managers))}; {fields} fields, {money} of them money; moved: {dict(moved)}")
        if len(months) != 100 or money == 0:
            wrong.append(f"{names[0]}: {len(months)} months, {money} fields of money")
    print("\n".join(wrong[:12]))
    print(json.dumps({"judgment": "5, months", "holds": not wrong, "wrong": len(wrong)}))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
