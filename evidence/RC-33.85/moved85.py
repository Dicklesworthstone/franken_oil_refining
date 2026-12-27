"""Does a day of the refinery with the viscosities differ from the day before them in anything else? usage: moved85.py OLD_DAY DAY

Both files may be packed with gzip. Every line that is no row of a viscosity has to stand in both, in the same order. Exit 0 if so.
"""
import gzip
import sys
from collections import Counter


def lines(path):
    opened = gzip.open if path.endswith(".gz") else open
    with opened(path, "rt", encoding="utf-8") as f:
        return f.read().splitlines()


def is_new(line):
    cells = line.split("\t")
    return len(cells) == 7 and cells[0].isdigit() and cells[2].startswith("viscosity_")


old, new = lines(sys.argv[1]), lines(sys.argv[2])
kept = [line for line in new if not is_new(line)]
rows = [line.split("\t") for line in new if is_new(line)]
print(f"{len(old)} lines before, {len(new)} now, {len(rows)} of them rows of a viscosity, {sum(row[3] == '' for row in rows)} of these empty")
print("units", dict(Counter(row[4] for row in rows)), "levels", dict(Counter(row[5] for row in rows)))
same = kept == old and bool(rows)
print("every other line is the same, in the same order" if same else "OTHER LINES DIFFER")
if not same:
    before, after = Counter(old), Counter(kept)
    print("gone", list((before - after).items())[:8])
    print("new", list((after - before).items())[:8])
sys.exit(0 if same else 1)
