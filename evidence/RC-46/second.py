"""second_rins.py ENTRIES RINS: holds each line of `refinery_month rins` against the month's booked entries (`refinery_month books ... entries`).

No code of FORL and not its method: the gasoline is what the unit ran down into the gasoline tank by the books, and the cheapest cost is the best corner of the
dual problem, found by trying them all in fractions. What the line says was bought is priced again, and so are the dollars a barrel and a ton. The percentages were
typed here from the Code of Federal Regulations and not from the crate."""
import collections
import fractions
import itertools
import json
import math
import sys

F = fractions.Fraction
STANDARDS = {2025: ("0.71", "3.15", "4.31", "13.13"), 2026: ("0.79", "5.24", "6.42", "15.50"), 2027: ("0.84", "5.37", "6.61", "15.78")}
DOLLARS = {"D3": F("3.00"), "D4": F("1.95"), "D5": F("1.95"), "D6": F("1.79")}
SERVES = {"D3": (1, 0, 1, 1), "D4": (0, 1, 1, 1), "D5": (0, 0, 1, 1), "D6": (0, 0, 0, 1)}
NAMES = ("cellulosic", "biomass-based diesel", "advanced", "total")
TON_FG = 10**21


def solve(rows, right):
    """The one point where four equations meet, or None."""
    rows = [list(map(F, row)) + [F(one)] for row, one in zip(rows, right)]
    for at in range(4):
        pivot = next((k for k in range(at, 4) if rows[k][at]), None)
        if pivot is None:
            return None
        rows[at], rows[pivot] = rows[pivot], rows[at]
        rows[at] = [one / rows[at][at] for one in rows[at]]
        for k in range(4):
            if k != at:
                rows[k] = [a - rows[k][at] * b for a, b in zip(rows[k], rows[at])]
    return [row[4] for row in rows]


def least(owed):
    """The least that four nested obligations cost for a gallon: the most that they are worth if no certificate is worth more than its price."""
    walls = [(SERVES[code], DOLLARS[code]) for code in DOLLARS]
    walls += [(tuple(int(k == at) for k in range(4)), F(0)) for at in range(4)]
    best = F(0)
    for four in itertools.combinations(walls, 4):
        point = solve([row for row, _ in four], [one for _, one in four])
        if point is None or min(point) < 0:
            continue
        if all(sum(a * b for a, b in zip(SERVES[code], point)) <= DOLLARS[code] for code in DOLLARS):
            best = max(best, sum(a * b for a, b in zip(owed, point)))
    return best


entries, rins = sys.argv[1:]
gasoline, opened = collections.Counter(), {}
for line in open(entries):
    if not line.startswith("{"):
        continue  # the closing line that says that all this is made up
    line = json.loads(line)
    if "entry" not in line:
        for tank in line["tanks"]:
            if tank["holds"] == "gasoline":
                opened[line["month"]] = tank["tank"]
        continue
    legs = line["legs"]
    if len(legs) and line["entry"] and any("REFINERY" in leg[0] for leg in legs):
        for name, _, fg in legs:
            if "/TK-" in name and fg > 0:
                gasoline[line["month"], name] += fg
wrong = months = 0
for line in open(rins):
    if not line.startswith("{"):
        continue  # the closing line that says that all this is made up
    line = json.loads(line)
    month = line["month"]
    fg = gasoline[month, opened[month]]
    gallons = math.floor(F(fg, TON_FG) / F("0.1181") * 42)
    owed = [F(one) / 100 for one in STANDARDS[line["year"]]]
    cents = math.ceil(least(owed) * gallons * 100)
    ours = dict(zip(NAMES, (float(round(one * gallons, 1)) for one in owed)))
    said = round(line["cost_usd"] * 100)
    bought = sum(one for _, one in line["buys"])
    paid = float(sum(DOLLARS[code] * F(str(one)) for code, one in line["buys"]))
    barrel = float(least(owed) * 42)
    ton = barrel / 0.1181
    served = [sum(rins for code, rins in line["buys"] if SERVES[code][k]) for k in range(4)]
    good = (gallons == line["gallons"] and cents == said and all(abs(ours[k] - line["owes"][k]) < 0.11 for k in NAMES)
            and all(have > need - 0.5 for have, need in zip(served, ours.values())) and abs(bought - ours["total"]) < 0.5
            and abs(paid - line["cost_usd"]) < 0.6 and abs(barrel - line["usd_a_barrel"]) < 2e-6
            and abs(ton - line["home_must_pay_more_usd_a_ton"]) < 0.006)
    months += 1
    wrong += not good
    if not good:
        print("differs:", month, gallons, line["gallons"], cents, said, round(paid, 2), barrel, ton, ours, line)
print(f"{months} months, {wrong} wrong")
raise SystemExit(1 if wrong or not months else 0)
