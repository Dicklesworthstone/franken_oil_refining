"""The first hour of every twelve, for the repository. Usage: excerpt82.py TABLE FIRST SECOND HOURS_OUT FORECAST_OUT

TABLE is a table of table82.py. FIRST and SECOND are what FORL's test printed. The two files have the form that turbine_seasons_reference.py reads.
"""
import re
import sys
from pathlib import Path

table, first, second, hours_out, forecast_out = map(Path, sys.argv[1:])
COLUMNS = "month mark first_steam_k first_copy_k steam_k copy_k warm_k power_w line_w share_w".split()
kept = lambda cells: (int(cells[1]) - 1) % 12 == 0


def printed(path, word, width):
    rows = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = line.split("\t")
        if cells[0] == word:
            assert len(cells) == width + 3, line
            rows[cells[1], cells[2]] = cells[3:]
    assert len(rows) == 1382, (path, len(rows))
    return rows


lines = table.read_text(encoding="utf-8").splitlines()
head = [line for line in lines if line.startswith("# set ") or line.startswith("month\t")]
body = [line.split("\t") for line in lines if line not in head]
assert len(body) == 1382
body = [cells for cells in body if kept(cells)]
ahead, both = printed(first, "first", 2), printed(second, "second", 6)
learned = re.findall(r"^number (\S+) ([-+0-9.e]+)$", second.read_text(encoding="utf-8"), re.M)
names = "before_k before_pa_s_kg bundle power copy_w_k line_w line_j_kg efficiency".split()
learned = {name: value for name, value in learned if name in names}
assert list(learned) == names, learned
with open(hours_out, "x", encoding="utf-8") as f:
    f.write("\n".join(head + ["\t".join(cells) for cells in body]) + "\n")
with open(forecast_out, "x", encoding="utf-8") as f:
    f.write("".join(f"# set {name} {value}\n" for name, value in learned.items()) + "\t".join(COLUMNS) + "\n")
    f.write("".join("\t".join([*cells[:2], *ahead[cells[0], cells[1]], *both[cells[0], cells[1]]]) + "\n" for cells in body))
print("EXCERPT", len(body), "hours")
