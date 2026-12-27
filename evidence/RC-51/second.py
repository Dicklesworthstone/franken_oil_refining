"""second.py READINGS.tsv PERIOD WASH_USD FUEL_USD_GJ EFFICIENCY SHARE DAYS_OUT: the day of a wash from an exchanger's own thermometers, written for itself.
Its oils' heat is integrated in closed form and the outlets are found by bisection; nothing is taken from FORL."""
import json, math, sys

GRAVITY = {"residue": 141.5 / (131.5 + 18.4), "crude": 141.5 / (131.5 + 35.0)}
WATER = 999.016


def heat(name, c):  # J/kg above 0 deg C, NBS Miscellaneous Publication 97, equation 5
    f0, k = 0.388 + 0.00045 * 32, 0.00045 * 0.9
    return 4186.8 / math.sqrt(GRAVITY[name]) * (f0 * c + k * c * c)


def bisect(f, low, high):
    a = f(low)
    for _ in range(200):
        mid = (low + high) / 2
        if (f(mid) > 0) == (a > 0):
            low = mid
        else:
            high = mid
    return (low + high) / 2


def mean(a, b):
    return a if abs(a - b) < 1e-9 else (a - b) / math.log(a / b)


def rows(path, period):
    out = []
    with open(path, encoding="utf-8") as text:
        head = text.readline().rstrip("\n").split("\t")
        for line in text:
            r = dict(zip(head, line.rstrip("\n").split("\t")))
            if r["period"] == period:
                r = {k: float(v) for k, v in r.items() if k != "period"}
                r["day"] = max(r["from_day"] - r["first_day"], 0.0)
                out.append(r)
    return out


def ways(r):
    hot = r["residue_m3_h"] * WATER * GRAVITY["residue"] / 3600
    cold = r["crude_m3_h"] * WATER * GRAVITY["crude"] / 3600
    return hot, cold


def duties(r):
    hot, cold = ways(r)
    return hot * (heat("residue", r["residue_in_c"]) - heat("residue", r["residue_out_c"])), cold * (heat("crude", r["crude_out_c"]) - heat("crude", r["crude_in_c"]))


def coefficient(r):
    d = sum(duties(r)) / 2
    return d / mean(r["residue_in_c"] - r["crude_out_c"], r["residue_out_c"] - r["crude_in_c"])


def would(r, ua):
    hot, cold = ways(r)
    top = min(hot * (heat("residue", r["residue_in_c"]) - heat("residue", r["crude_in_c"])), cold * (heat("crude", r["residue_in_c"]) - heat("crude", r["crude_in_c"])))

    def miss(duty):
        h = bisect(lambda c: heat("residue", r["residue_in_c"]) - heat("residue", c) - duty / hot, r["crude_in_c"] - 50, r["residue_in_c"])
        c = bisect(lambda c: heat("crude", c) - heat("crude", r["crude_in_c"]) - duty / cold, r["crude_in_c"], r["residue_in_c"] + 50)
        a, b = r["residue_in_c"] - c, h - r["crude_in_c"]
        return duty - ua * mean(a, b) if a > 0 and b > 0 else 1.0
    return bisect(miss, 0.0, top)


def study(path, period, wash, fuel, efficiency, share, days_out):
    read = rows(path, period)
    ua = coefficient(read[0])
    usd = share / efficiency * 86400 / 1e9 * fuel  # dollars a day for each watt
    ends = [r["day"] for r in read[1:]]
    ends.append(ends[-1] + 25)
    told, gone, said, idle = [], 0.0, None, []
    clean = [would(r, ua) for r in read]
    out = days_out * clean[0] * usd
    for r, end, best in zip(read, ends, clean):
        now = sum(duties(r)) / 2
        lost = (best - now) * usd
        average = (wash + out + gone) / (r["day"] + days_out)
        right = lost * (r["day"] + days_out) - gone - out
        if said is None and lost >= average:
            said = r["day"]
        told.append({"day": r["day"], "mw": now / 1e6, "clean_mw": best / 1e6, "sides_apart": abs(duties(r)[0] - duties(r)[1]) / now, "usd_a_day": lost, "average": average, "right_for": right})
        gone += lost * (end - r["day"])
    span = int(ends[-1])
    best_day, best_cost, run = None, math.inf, 0.0
    costs = {}
    for day in range(1, span + 1):
        i = max(n for n, r in enumerate(read) if r["day"] <= day - 1)
        run += told[i]["usd_a_day"]
        costs[day] = (wash + out + run) / (day + days_out)
        if costs[day] < best_cost:
            best_day, best_cost = day, costs[day]
    return {"period": period, "said": said, "said_cost": costs.get(int(said)) if said else None, "best": best_day, "best_cost": best_cost, "end": span, "end_cost": costs[span], "ua": ua, "out": out}, told


if __name__ == "__main__":
    path, period, *rest = sys.argv[1:]
    end, told = study(path, period, *map(float, rest))
    for line in told:
        print(json.dumps(line))
    print(json.dumps(end))
