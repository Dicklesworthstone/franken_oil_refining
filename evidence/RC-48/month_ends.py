"""month_ends.py PROOF.jsonl: how full the product tanks are when a month is over, and how far its made-up prices move. Holds no part of FORL.

PROOF.jsonl is what `refinery_month proof MONTHS DAYS` printed. The months of RC-44 were played by the rule until RC-48."""
import json
import math
import statistics
import sys


def ends(month):
    """What each tank holds at the end: what it opened with, what the runs made, less what was sold."""
    held = [tank["opens_fg"] for tank in month["tanks"]]
    for _, _, setting, hours in month["ran"]:
        for tank, made in enumerate(month["settings"][setting]["makes_fg_h"], 1):
            held[tank] += made * hours
    for _, tank, sold in month["sold"]:
        held[tank] -= sold
    return held


with open(sys.argv[1], encoding="utf-8") as file:
    months = [json.loads(line) for line in file if line.startswith('{"proof"')]
cheap, dear = [], []
for month in months:
    for tank, held, price in list(zip(month["tanks"], ends(month), month["prices"][-1]))[1:]:
        off = price / tank["usual"] - 1
        if abs(off) > 0.01:
            (cheap if off < 0 else dear).append(held / tank["room_fg"])
print(f"{len(months)} months, {months[0]['proof']} to {months[-1]['proof']}")
print("product tanks at the end, where the last price is more than 1 in 100 off the usual one:")
print(f"  cheaper than usual: {100 * statistics.mean(cheap):.0f}% full ({len(cheap)} tanks); dearer: {100 * statistics.mean(dear):.0f}% full ({len(dear)} tanks)")
print("price over that of crude, change of its logarithm from the first morning of a month to its last, standard deviation:")
for tank, about in enumerate(months[0]["tanks"]):
    if tank:
        moves = [math.log(m["prices"][-1][tank] / m["prices"][-1][0]) - math.log(m["prices"][0][tank] / m["prices"][0][0]) for m in months]
        print(f"  {about['name']}: {statistics.pstdev(moves):.3f}")
