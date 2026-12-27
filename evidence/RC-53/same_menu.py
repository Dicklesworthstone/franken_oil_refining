"""same_menu.py wide100.jsonl hundred.tsv: with the menu of eight, does each month end as it did before RC-53? hundred.tsv is evidence/RC-48's table of the same hundred months."""
import csv
import json
import sys

before = {int(row["month"]): row for row in csv.DictReader(open(sys.argv[2], encoding="utf-8"), delimiter="\t")}
now = {}
for line in open(sys.argv[1], encoding="utf-8"):
    if line.startswith("{") and "\"month\"" in line:
        month = json.loads(line)
        now[month["month"]] = month["menu"]
assert sorted(before) == sorted(now) == list(range(2001, 2101))
for name, column in (("earned_usd", "plans_ahead_usd"), ("most_usd", "ceiling_usd")):
    apart = [abs(now[m][name] - int(before[m][column])) for m in now]
    print(f"{name}: {sum(d == 0 for d in apart)} of 100 months are the same to the dollar, the farthest is {max(apart)} dollars apart")
