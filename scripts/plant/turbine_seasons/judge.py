"""Holds the two stamped forecasts of RC-33.81 against the plant's hours, as the rule says. Usage: judge82.py TABLE FIRST SECOND

TABLE is table82.py's last stage, FIRST and SECOND are what FORL's test printed. Judgments 7 to 9 are not made here.
"""
import re
import sys
from pathlib import Path

import numpy as np

table, first, second = (Path(name).read_text(encoding="utf-8").splitlines() for name in sys.argv[1:4])
sets = {name: float(value) for name, value in (line.split(" ")[2:4] for line in table if line.startswith("# set "))}
seen = {}
for line in table:
    cells = line.split("\t")
    if cells[0] in ("january", "july"):
        seen.setdefault(cells[0], []).append([float(x) for x in cells[1:]])
seen = {month: np.array(rows) for month, rows in seen.items()}
MARK, WATER, STEAM, KELVIN, DROP, SHARE, DRY, EFFECT, HEAT, POWER = range(10)
assert {month: rows.shape for month, rows in seen.items()} == {"january": (638, 10), "july": (744, 10)}


def forecast(lines, word, width):
    rows = {"january": [], "july": []}
    for line in lines:
        cells = line.split("\t")
        if cells[0] == word:
            rows[cells[1]].append([float(x) for x in cells[2:]])
    rows = {month: np.array(found) for month, found in rows.items()}
    for month, found in rows.items():
        assert found.shape == (len(seen[month]), width) and np.array_equal(found[:, 0], seen[month][:, MARK]), (word, month, found.shape)
    return rows


ahead, both = forecast(first, "first", 3), forecast(second, "second", 7)
numbers = dict(re.findall(r"^number (\S+) (\S+)$", "\n".join(second), re.M))
MONTHS = ("january", "july")
kelvin = {month: seen[month][:, KELVIN] + 273.15 for month in MONTHS}
watt = {month: seen[month][:, POWER] * 1e6 for month in MONTHS}
flow = {month: seen[month][:, STEAM] / 3.6 for month in MONTHS}


def rms(miss):
    """Root mean square. An hour without an answer makes it infinite."""
    return float(np.sqrt(np.mean(np.where(np.isfinite(miss), miss, np.inf) ** 2)))


def says(name, holds, told):
    print(f"verdict {name} {'holds' if holds else 'fails'}: {told}")


def days(forl, copy):
    """On how many of July's 31 days FORL misses by less."""
    return sum(rms(a) < rms(b) for a, b in zip(forl.reshape(31, 24), copy.reshape(31, 24), strict=True))


# 1
miss = {month: ahead[month][:, 1] - kelvin[month] for month in MONTHS}
copy = {month: ahead[month][:, 2] - kelvin[month] for month in MONTHS}
near = [rms(miss[month]) for month in MONTHS]
far = [rms(copy[month]) for month in MONTHS]
says("nothing_set", all(a <= 1.5 for a in near) and all(a < b for a, b in zip(near, far, strict=True)),
     f"{near[0]:.3f} K in January and {near[1]:.3f} K in July where 1.5, the design's coefficient {far[0]:.3f} and {far[1]:.3f}")
print(f"told mean miss with nothing set: January {np.mean(miss['january']):+.3f} K, July {np.mean(miss['july']):+.3f} K")

# 2 and 3
miss_k, copy_k = both["july"][:, 1] - kelvin["july"], both["july"][:, 2] - kelvin["july"]
says("july_steam", rms(miss_k) <= 0.8, f"{rms(miss_k):.3f} K where 0.8")
better = days(miss_k, copy_k)
says("beside_the_coefficient", rms(miss_k) < rms(copy_k) and better >= 21, f"{rms(miss_k):.3f} against {rms(copy_k):.3f} K, better on {better} of 31 days where 21")

# 4 and 5
off = {name: both["july"][:, column] / watt["july"] - 1 for name, column in (("forl", 4), ("line", 5), ("share", 6))}
part = {name: 100 * rms(values) for name, values in off.items()}
says("july_power", part["forl"] <= 3, f"{part['forl']:.2f} in 100 where 3")
won = {name: days(off["forl"], off[name]) for name in ("line", "share")}
says("beside_two_copies", all(part["forl"] < part[name] and won[name] >= 21 for name in won),
     f"{part['forl']:.2f} against January's line {part['line']:.2f} and its efficiency {part['share']:.2f}, better on {won['line']} and {won['share']} of 31 days where 21")


# 6
def cost(january_w, july_w):
    slope, height = np.polyfit(flow["january"], january_w, 1)
    return float(np.mean(height + slope * flow["july"] - july_w))


measured, own = cost(watt["january"], watt["july"]), cost(both["january"][:, 4], both["july"][:, 4])
share_cost = cost(both["january"][:, 6], both["july"][:, 6])
if measured < 0.01 * np.mean(watt["july"]):
    print(f"verdict cost void: {measured / 1e6:.3f} MW is below 1 in 100 of the power")
else:
    apart = 100 * (own / measured - 1)
    says("cost", abs(apart) <= 15, f"FORL {own / 1e6:.3f} MW against {measured / 1e6:.3f}, {apart:+.1f} in 100 where 15; the constant efficiency {share_cost / 1e6:.3f}")

# Told
print(f"told mean miss of July: steam {np.mean(miss_k):+.3f} K, power {100 * np.mean(off['forl']):+.2f} in 100; copies {np.mean(copy_k):+.3f} K, "
      f"{100 * np.mean(off['line']):+.2f} and {100 * np.mean(off['share']):+.2f} in 100")
again = {month: both[month][:, 1] - kelvin[month] for month in MONTHS}
print(f"told January with its own numbers: steam {rms(again['january']):.3f} K, power {100 * rms(both['january'][:, 4] / watt['january'] - 1):.2f} in 100")
order = np.argsort(seen["july"][:, WATER], kind="stable")
for name, hours in (("coldest", order[:10]), ("warmest", order[-10:])):
    print(f"told July's ten {name} hours, water {seen['july'][hours, WATER].mean():.2f} C: steam {np.mean(miss_k[hours]):+.3f} K, power {100 * np.mean(off['forl'][hours]):+.2f} in 100")
warm = seen["july"][:, WATER] + seen["july"][:, EFFECT] * (seen["july"][:, KELVIN] - seen["july"][:, WATER])
print(f"told gap between steam and leaving water in July: measured {np.mean(seen['july'][:, KELVIN] - warm):.3f} K, FORL {np.mean(both['july'][:, 1] - both['july'][:, 3]):.3f} K")
beyond = np.sum((flow["july"] < flow["january"].min()) | (flow["july"] > flow["january"].max()))
print(f"told July hours with more or less steam than any of January's: {beyond}; hours refused: {int(np.sum(~np.isfinite(both['july'][:, 1])))}")
print("told numbers of January:", ", ".join(f"{name} {float(value):.6g}" for name, value in numbers.items() if re.fullmatch(r"[-+0-9.e]+", value)))
print("JUDGED")
