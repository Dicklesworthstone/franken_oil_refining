"""landed.py SECOND LANDED: are the months that the landed program played again those of the second hundred, in every number but the time it took?"""
import json
import sys


def months(path):
    with open(path, encoding="utf-8") as file:
        lines = [json.loads(line) for line in file if line.startswith("{")]
    bare = lambda value: {k: bare(v) for k, v in value.items() if k != "ms"} if isinstance(value, dict) else value
    return {line["month"]: bare(line) for line in lines if "month" in line}


second, landed = map(months, sys.argv[1:])
same = [month for month, line in landed.items() if second[month] == line]
print(f"{len(same)} of {len(landed)} months the same: {', '.join(map(str, landed))}")
sys.exit(len(same) != len(landed) or not landed)
