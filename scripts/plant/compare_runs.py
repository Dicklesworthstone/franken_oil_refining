#!/usr/bin/env python3
"""Lay what two versions of an example print side by side, number by number (RC-33.61, RC-33.62).

    python3 -I scripts/plant/compare_runs.py OLD NEW [--within 1e-9]
    python3 -I scripts/plant/compare_runs.py OLD NEW --seconds [--within 0.75 --units SITE]
    python3 -I scripts/plant/compare_runs.py OLD NEW --state [--within 1e-8]
    python3 -I scripts/plant/compare_runs.py OLD NEW --shared [--but SITE]

An example prints JSON objects, one to a line. The texts in a line say what its numbers belong to. Every number must be in both files.
Lines that are no JSON objects must be the same.

Without `--seconds` a number may move by the part that `--within` states, 1 in 10^9 if nothing is said. With `--seconds` the files hold run
times, which an example prints on its error output, and the times of all `--units` together may be at most `--within` of the old ones.

With `--state` both are state files (docs/twin.md, section 6; RC-33.62). Header, rows, names, units, levels and sources must be the same to the
letter. A value may move by the part that `--within` states of the largest value that its quantity has anywhere in the old file, 1 in 10^8 if
nothing is said. One JSON line for each quantity that moved tells where it moved most.

With `--shared` the new state file may hold units and streams that the old one lacks, and the other way round (RC-33.68). Every row of an object and
quantity that stands in both must have the same text, value, unit, level and source, but for the objects after `--but`. The names that stand in only one
file are told.

One JSON line for each number that moved, or for each time, goes to standard output with ts, quantity, old, new, gap and ok. The last line counts.
Exit 0 only if nothing moved too far, 1 if something did, 2 if a file cannot be read.
"""

import argparse
import collections
import datetime
import json
import math
import pathlib
import sys


def read(path):
    """The numbers of a file by what they belong to, and its other lines."""
    numbers, rest, seen = {}, [], collections.Counter()
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("{"):
            rest.append(line)
            continue
        row = json.loads(line)
        texts = " ".join(str(value) for value in row.values() if isinstance(value, str))
        seen[texts] += 1
        for name, value in row.items():
            if isinstance(value, (int, float)):
                numbers[f"{texts} {name}" + (f" #{seen[texts]}" if seen[texts] > 1 else "")] = value
    return numbers, rest


def state(path):
    """The header of a state file, the text of its rows without their values, and the values."""
    lines = path.read_text(encoding="utf-8").splitlines()
    head = [line for line in lines if line.startswith("#")]
    rows = [line.split("\t") for line in lines if not line.startswith("#")]
    head.append("\t".join(rows[0]))
    at = rows[0].index("value")
    return head, [tuple(row[:at] + row[at + 1 :]) for row in rows[1:]], [row[at] for row in rows[1:]]


def compare_states(old_path, new_path, within):
    (old_head, old_rows, old), (new_head, new_rows, new) = state(old_path), state(new_path)
    if not old:
        raise ValueError(f"no rows in {old_path}")
    same_text = old_head == new_head and old_rows == new_rows
    largest, worst = collections.defaultdict(float), {}
    for row, value in zip(old_rows, old):
        largest[row[2]] = max(largest[row[2]], abs(float(value or 0)))
    moved = holes = 0
    for row, before, after in zip(old_rows, old, new):
        if before == after:
            continue
        if not before or not after:
            holes += 1
            continue
        moved += 1
        gap = abs(float(after) - float(before)) / largest[row[2]] if largest[row[2]] else math.inf
        if gap >= worst.get(row[2], (-1.0,))[0]:
            worst[row[2]] = (gap, f"{row[1]} at {row[0]} s", before, after)
    for quantity, (gap, where, before, after) in sorted(worst.items(), key=lambda item: -item[1][0]):
        say(quantity=quantity, where=where, old=float(before), new=float(after), gap=gap, ok=gap <= within)
    ok = same_text and not holes and all(gap <= within for gap, *_ in worst.values())
    say(quantity="all of them", numbers=len(old), moved=moved, same_text=same_text, values_only_in_one=holes, ok=ok)
    return ok


def compare_shared(old_path, new_path, but):
    """By time, object and quantity, whatever the order of the rows."""
    files = []
    for path in (old_path, new_path):
        _, rows, values = state(path)
        files.append({row[:3]: (value, *row[3:]) for row, value in zip(rows, values)})
        if len(files[-1]) != len(rows) or not rows:
            raise ValueError(f"no rows, or one twice, in {path}")
    old, new = files
    both = old.keys() & new.keys()
    counted = [key for key in both if key[1] not in but]
    moved = sorted(key for key in counted if old[key] != new[key])
    for key in moved[:20]:
        say(quantity=" ".join(key[1:]), time=key[0], old=old[key], new=new[key], ok=False)
    objects = [{key[1] for key in one} for one in files]
    whole = [sorted(one - other) for one, other in (objects, objects[::-1])]
    # An object that stands in both files may still have lost or gained a quantity.
    parts = [sorted({" ".join(key[1:]) for key in one.keys() - both if key[1] in objects[0] & objects[1]}) for one in files]
    say(quantity="only in the old file", objects=whole[0], quantities=parts[0], ok=True)
    say(quantity="only in the new file", objects=len(whole[1]), units=sorted({name.split("/")[0].split(".")[0] for name in whole[1]}), quantities=parts[1], ok=True)
    ok = bool(counted) and not moved
    say(quantity="all that both files hold", numbers=len(counted), left_out=len(both) - len(counted), moved=len(moved), ok=ok)
    return ok


def say(**row):
    now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    print(json.dumps({"ts": now, **row}))


def main():
    options = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    options.add_argument("old", type=pathlib.Path)
    options.add_argument("new", type=pathlib.Path)
    options.add_argument("--within", type=float)
    options.add_argument("--seconds", action="store_true")
    options.add_argument("--state", action="store_true")
    options.add_argument("--shared", action="store_true")
    options.add_argument("--but", nargs="+", default=[])
    options.add_argument("--units", nargs="+", default=["SITE"])
    options = options.parse_args()
    if options.shared:
        return compare_shared(options.old, options.new, options.but)
    if options.state:
        return compare_states(options.old, options.new, 1e-8 if options.within is None else options.within)
    (old, old_rest), (new, new_rest) = read(options.old), read(options.new)
    if not old:
        raise ValueError(f"no numbers in {options.old}")
    same_names = old.keys() == new.keys()

    if options.seconds:
        within = 0.75 if options.within is None else options.within
        names = [f"{unit} seconds" for unit in options.units]
        for name in names:
            say(quantity=name, old=old[name], new=new[name], gap=new[name] / old[name] if old[name] else None, ok=True)
        part = math.fsum(new[name] for name in names) / math.fsum(old[name] for name in names)
        ok = same_names and part <= within
        say(quantity="all of them", old=1.0, new=part, gap=part, ok=ok)
        return ok

    within = 1e-9 if options.within is None else options.within
    gaps = []
    for name in old.keys() & new.keys():
        if old[name] != new[name]:
            gaps.append((abs(new[name] - old[name]) / max(abs(new[name]), abs(old[name])), name))
    gaps.sort(reverse=True)
    for gap, name in gaps:
        say(quantity=name, old=old[name], new=new[name], gap=gap, ok=gap <= within)
    ok = same_names and old_rest == new_rest and all(gap <= within for gap, _ in gaps)
    only = sorted(old.keys() ^ new.keys())[:5]
    say(quantity="all of them", numbers=len(old), moved=len(gaps), only_in_one=only, other_lines_same=old_rest == new_rest, ok=ok)
    return ok


if __name__ == "__main__":
    try:
        sys.exit(0 if main() else 1)
    except (OSError, KeyError, ValueError, ZeroDivisionError) as error:
        print(f"compare_runs: {type(error).__name__}: {error}", file=sys.stderr)
        sys.exit(2)
