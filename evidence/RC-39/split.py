"""split.py FILE...: splits plan against actual again, from the lines of `refinery_month closes MONTHS DAYS FIRST books`.

Shares no code with FORL and works another way: it walks through all 24 orders of the four causes and changes one after the other, and it
matches planned and real trades along the running total of their masses."""
import itertools
import json
import sys
from fractions import Fraction

CAUSES = ("price", "yield", "volume", "timing")


def pairs(plan, real):
    """Trades of one stock and one direction side by side along their running total: (mass planned, mass real, day planned, day real)."""
    def edges(trades):
        at, out = 0, []
        for day, mass in trades:
            out.append((at, at + mass, day))
            at += mass
        return out, at
    (a, planned), (b, happened) = edges(plan), edges(real)
    cuts = sorted({x for one in (a, b) for start, end, _ in one for x in (start, end)})
    day = lambda one, x: next((d for start, end, d in one if start <= x < end), None)
    for low, high in zip(cuts, cuts[1:]):
        p, r = day(a, low), day(b, low)
        yield (high - low if p is not None else 0, high - low if r is not None else 0, p if p is not None else r, r if r is not None else p)


def worth(plan, real, matched, chosen):
    """The month's cents with the causes in `chosen` as they happened."""
    side = lambda cause: real if cause in chosen else plan
    price, amounts, yields = side("price"), side("volume"), side("yield")
    held = list(amounts["opened_mg"])
    cents = -sum(m * c for m, c in zip(held, price["stocks_cents_a_ton"]))
    for stock, sign, mp, mr, dp, dr in matched:
        mass = sign * (mr if "volume" in chosen else mp)
        cents -= mass * price["cents_a_ton"][dr if "timing" in chosen else dp][stock]
        held[stock] += mass
    for n, run in enumerate(amounts["runs"]):
        made = yields["runs"][n]
        if not made["hours"]:  # It never ran there, so nobody knows its yields.
            made = (plan if yields is real else real)["runs"][n]
        held = [h + run["hours"] * e for h, e in zip(held, made["each_mg"])]
    return cents + sum(m * c for m, c in zip(held, price["stocks_cents_a_ton"]))


def split(plan, real):
    matched = []
    for stock in range(len(plan["opened_mg"])):
        for sign in (1, -1):
            mine = lambda side: sorted((d, abs(m)) for d, s, m in side["trades_mg"] if s == stock and m * sign > 0)
            matched += [(stock, sign, *four) for four in pairs(mine(plan), mine(real))]
    sums = {cause: [] for cause in CAUSES}
    for order in itertools.permutations(CAUSES):
        done, before = set(), worth(plan, real, matched, set())
        for cause in order:
            done.add(cause)
            after = worth(plan, real, matched, done)
            sums[cause].append(after - before)
            before = after
    ends = worth(plan, real, matched, set()), worth(plan, real, matched, set(CAUSES))
    dollars = lambda x: float(Fraction(x, 100 * 10**9))
    return [dollars(x) for x in ends], {c: (dollars(Fraction(sum(v), len(v))), dollars(min(v)), dollars(max(v))) for c, v in sums.items()}


if __name__ == "__main__":
    lines = [json.loads(line) for name in sys.argv[1:] for line in open(name) if line.startswith('{"month"')]
    said = {(l["month"], l["closes"]): l for l in lines if "planned_usd" in l}
    books = {(l["month"], l["closes"], l["books"]): l for l in lines if "books" in l}
    worst = 0.0
    for key, line in said.items():
        plan, real = books[*key, "planned"], books[*key, "earned"]
        ends, parts = split(plan, real)
        off = [ends[1] - ends[0] - sum(p[0] for p in parts.values())]
        off += [ends[1] - ends[0] + line["wear_usd"] - (line["earned_usd"] - line["planned_usd"])]
        for cause, (mean, low, high) in parts.items():
            off += [mean - line[f"{cause}_usd"], low - line[f"{cause}_range_usd"][0], high - line[f"{cause}_range_usd"][1]]
        worst = max(worst, *map(abs, off))
        assert max(map(abs, off)) < 5, (key, off)
    assert said
    print(f"{len(said)} closed months split again: every part and both ends agree, the worst to {worst:.2f} dollars")
