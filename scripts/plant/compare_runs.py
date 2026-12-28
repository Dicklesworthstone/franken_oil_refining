#!/usr/bin/env python3
"""Lay what two versions of an example print side by side, number by number (RC-33.61, RC-33.62, RC-33.89).

    python3 -I scripts/plant/compare_runs.py OLD NEW [--within 1e-9]
    python3 -I scripts/plant/compare_runs.py OLD NEW --seconds [--within 0.75 --units SITE]
    python3 -I scripts/plant/compare_runs.py OLD NEW --state [--within 1e-8]
    python3 -I scripts/plant/compare_runs.py OLD NEW --shared [--complete] [--but SITE 'COLD*'] [--hair 'BURNERS.*']
    python3 -I scripts/plant/compare_runs.py --self-test

An example prints JSON objects, one to a line. The texts in a line say what its numbers belong to. Every number must be in both files.
Lines that are no JSON objects must be the same.

Without `--seconds` a number may move by the part that `--within` states, 1 in 10^9 if nothing is said. With `--seconds` the files hold run
times, which an example prints on its error output, and the times of all `--units` together may be at most `--within` of the old ones.

With `--state` both are state files (docs/twin.md, section 6; RC-33.62). Header, rows, names, units, levels and sources must be the same to the
letter. A value may move by the part that `--within` states of the largest value that its quantity has anywhere in the old file, 1 in 10^8 if
nothing is said. One JSON line for each quantity that moved tells where it moved most.

With `--shared` the new state file may hold units and streams that the old one lacks, and the other way round (RC-33.68). Every row of an object and
quantity that stands in both must have the same text, value, unit, level and source, but for the objects after `--but`. The names that stand in only one
file are told. With `--complete` no row of the old file may be missing in the new one, whatever its object. The objects after `--hair` may move by a hair:
50 micromoles, 50 J, 1e-7 kg and 1e-9 kg/s, and any other number by 1 in 10^12 of itself. A `*` in a name stands for any letters. An object that both lists
name counts to `--but`. A name in a list that fits no object is an error.

`--self-test` plants what each of these must see in a file of eight rows, and what each must let pass.

One JSON line for each number that moved, or for each time, goes to standard output with ts, quantity, old, new, gap and ok. The last line counts.
Exit 0 only if nothing moved too far, 1 if something did, 2 if a file cannot be read.
"""

import argparse
import collections
import contextlib
import datetime
import fnmatch
import io
import json
import math
import pathlib
import sys
import tempfile

# The burners share out one gas by whole micromoles. When one fire takes more, a component's last micromole may go to another fire, and a molecule of oil
# holds dozens of atoms. A joule more or less follows from that.
HAIR = {"mol": 5e-5, "J": 50.0, "kg": 1e-7, "kg/s": 1e-9}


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


def by_a_hair(old, new):
    """Whether two rows differ by no more than HAIR, and in their number alone."""
    (before, unit, *_), (after, *_) = old, new
    if old[1:] != new[1:] or not before or not after:
        return False
    before, after = float(before), float(after)
    return abs(after - before) <= max(HAIR.get(unit, 0.0), 1e-12 * abs(before))


def compare_shared(old_path, new_path, but=(), hair=(), complete=False):
    """By time, object and quantity, whatever the order of the rows."""
    files = []
    for path in (old_path, new_path):
        _, rows, values = state(path)
        files.append({row[:3]: (value, *row[3:]) for row, value in zip(rows, values)})
        if len(files[-1]) != len(rows) or not rows:
            raise ValueError(f"no rows, or one twice, in {path}")
    old, new = files
    both = old.keys() & new.keys()
    names = sorted({key[1] for key in old.keys() | new.keys()})
    fits = [{name for name in names if any(fnmatch.fnmatchcase(name, one) for one in patterns)} for patterns in (but, hair)]
    for one in (*but, *hair):
        if not any(fnmatch.fnmatchcase(name, one) for name in names):
            raise ValueError(f"no object is called {one}")
    counted = [key for key in both if key[1] not in fits[0]]
    other = [key for key in counted if old[key] != new[key]]
    slight = {key for key in other if key[1] in fits[1] and by_a_hair(old[key], new[key])}
    moved = sorted(key for key in other if key not in slight)
    for key in moved[:20]:
        say(quantity=" ".join(key[1:]), time=key[0], old=old[key], new=new[key], ok=False)
    objects = [{key[1] for key in one} for one in files]
    whole = [sorted(one - other) for one, other in (objects, objects[::-1])]
    # An object that stands in both files may still have lost or gained a quantity.
    parts = [sorted({" ".join(key[1:]) for key in one.keys() - both if key[1] in objects[0] & objects[1]}) for one in files]
    gone = len(old) - len(both)
    say(quantity="only in the old file", objects=whole[0], quantities=parts[0], rows=gone, ok=not (complete and gone))
    say(quantity="only in the new file", objects=len(whole[1]), units=sorted({name.split("/")[0].split(".")[0] for name in whole[1]}), quantities=parts[1], ok=True)
    ok = bool(counted) and not moved and not (complete and gone)
    say(quantity="all that both files hold", numbers=len(counted), left_out=len(both) - len(counted), by_a_hair=len(slight), moved=len(moved), ok=ok)
    return ok


def self_test():
    """Each fault alone. The old file holds two hours of a unit, a stream, another fire's smoke and the tower."""
    kinds = [("UNIT", "heat", "7.5", "J"), ("STREAM.0", "enthalpy", "3", "J"), ("FIRE.0", "amount.CO2", "100", "mol"), ("COOLING", "cooled", "9", "W")]
    rows = [[time, name, quantity, value, unit, "1", "x"] for time in ("0", "3600") for name, quantity, value, unit in kinds]
    lists = {"but": ["COOL*"], "hair": ["FIRE.*"], "complete": True}
    change = lambda row, value, at=3: [[*r[:at], value, *r[at + 1 :]] if i == row else r for i, r in enumerate(rows)]
    cases = [
        ("the same file", rows, lists, True),
        ("a new object", [*rows, ["0", "NEW", "heat", "1", "J", "1", "x"]], lists, True),
        ("the tower takes more", change(3, "12"), lists, True),
        ("another fire's smoke moves by 40 micromoles", change(2, "100.00004"), lists, True),
        ("another fire's smoke moves by 60 micromoles", change(2, "100.00006"), lists, False),
        ("another fire's smoke is no number", change(2, "nan"), lists, False),
        ("another fire's smoke gets a level", change(2, "2", 5), lists, False),
        ("a unit's heat moves by a hair", change(4, "7.5000001"), lists, False),
        ("a stream is gone", rows[:1] + rows[2:5] + rows[6:], lists, False),
        ("a stream is gone in one hour", rows[:5] + rows[6:], lists, False),
        ("a row of the tower is gone", rows[:3] + rows[4:], lists, False),
        ("a stream is gone and may be", rows[:1] + rows[2:5] + rows[6:], lists | {"complete": False}, True),
    ]
    bad = 0
    with tempfile.TemporaryDirectory() as folder:
        put = lambda name, these: (pathlib.Path(folder) / name).write_text("\n".join(["# state", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource", *("\t".join(r) for r in these)]) + "\n")
        old, new = (pathlib.Path(folder) / name for name in ("old.tsv", "new.tsv"))
        put("old.tsv", rows)
        for name, these, asked, due in cases:
            put("new.tsv", these)
            with contextlib.redirect_stdout(io.StringIO()):
                found = compare_shared(old, new, **asked)
            bad += found != due
            say(check="self-test", fault=name, accepted=found, ok=found == due)
        try:
            compare_shared(old, old, but=["NOBODY*"])
            found = True
        except ValueError:
            found = False
        bad += found
        say(check="self-test", fault="a name that fits nothing", accepted=found, ok=not found)
    return not bad


def say(**row):
    now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    print(json.dumps({"ts": now, **row}))


def main():
    options = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    options.add_argument("old", type=pathlib.Path, nargs="?")
    options.add_argument("new", type=pathlib.Path, nargs="?")
    options.add_argument("--self-test", action="store_true")
    options.add_argument("--within", type=float)
    options.add_argument("--seconds", action="store_true")
    options.add_argument("--state", action="store_true")
    options.add_argument("--shared", action="store_true")
    options.add_argument("--but", nargs="+", default=[])
    options.add_argument("--hair", nargs="+", default=[])
    options.add_argument("--complete", action="store_true")
    options.add_argument("--units", nargs="+", default=["SITE"])
    asker, options = options, options.parse_args()
    if options.self_test:
        return self_test()
    if options.old is None or options.new is None:
        asker.error("two files, please")
    if options.shared:
        return compare_shared(options.old, options.new, options.but, options.hair, options.complete)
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
