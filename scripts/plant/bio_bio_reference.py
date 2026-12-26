#!/usr/bin/env python3
"""The second calculation of the gas plant at Bío Bío (RC-33.69): drum, two absorbers and a stripper as one loop, on the design's feeds and on a day's.

    python3 scripts/plant/bio_bio_reference.py [--write | --check | --score] [--table FILE] [NAME ...]
    python3 scripts/plant/bio_bio_reference.py --flows THESIS

The judge is a thesis: Fariña Peña, Universidad de Concepción, 2025. The first form of this script gave the forecast that two outside authorities stamped before
the thesis's results were opened. Without an option it prints the forecast's numbers for both cases.

`--write` writes bio_bio_reference.tsv: both cases, the rival with one stage for each column, and each case with one choice made otherwise. `--check` calculates that
table again and compares, with NAMEs only those columns. `--table` compares with a copy. `--score` sets each column against the thesis by the bead's rule.

The thesis reserves all rights, so the repository holds none of its tables. bio_bio_flows.tsv has what FORL calculated from them: the fresh feeds added up substance
by substance, the two washes as flows, with their heaviest part cut along a boiling curve, and four sums of each recycle. `--flows` reads a copy of the thesis (PDF, needs
pdftotext) and calculates the named substances and the sums again. The cuts it can only add up, because the curve is a picture.

Equation of state and columns come from light_column_reference.py, gas_plant_reference.py and staged_reference.py. Everything else is written here.
"""
import csv
import math
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

from gas_plant_reference import WATER_60F, Blend, hot_density
from light_column_reference import PLANT, ZERO, table
from staged_reference import Tower

KG_CM2 = 98066.5  # Pa
GROUPS = {"C2": ("ethylene", "ethane"), "C3": ("propylene", "propane"), "C4": ("isobutene", "1-butene", "trans-2-butene", "cis-2-butene", "isobutane", "n-butane"),
          "hydrogen sulfide": ("hydrogen sulfide",)}
HEAVIER = ("1-pentene", "isopentane", "n-pentane", "n-hexane")  # and all cuts
JUDGED = {"design": ("absorber_gas", "absorber_bottoms", "cooler_1_in", "cooler_2_in", "second_absorber_gas", "second_absorber_oil", "stripper_gas"),
          "day": ("absorber_gas", "second_absorber_gas", "second_absorber_oil", "stripper_gas")}
CONTENTS = ("propylene", "propane", "c4_and_heavier")
COOLERS = (2, 20)  # The side coolers stand behind these trays of the first absorber, counted through both of its towers.
SAME = 1e-4  # as in gas_plant_reference.py: a temperature in K. Every other number is compared as a part of itself, SAME_PART.
SAME_PART = 1e-6
# One choice made otherwise in each: what the rule names as told and not judged. `gas` was added after the answers were known.
WAYS = {
    "forecast": {}, "one_stage": {"one": True}, "wash_less": {"wash": 0.9}, "wash_more": {"wash": 1.1}, "oil_less": {"oil": 0.9}, "oil_more": {"oil": 1.1},
    "reboiler_cooler": {"reboiler": -5.0}, "reboiler_warmer": {"reboiler": 5.0}, "few_stages": {"end": "least"}, "many_stages": {"end": "most"},
    "all_pairs": {"all_pairs": True}, "oil_of_the_text": {"text": True}, "nitrogen_closes": {"closes": True},
}
OF_THE_DAY = ("oil_of_the_text", "nitrogen_closes")


def printed():
    """The thesis's single numbers as FORL's tests read them, by case and quantity."""
    out = {}
    for row in table("figures.tsv"):
        if row["case"] in ("gas-plant/bio-bio-design", "gas-plant/bio-bio-day", "gas-plant/ideal-stages"):
            text = row["printed"].rstrip("%")
            dots = text.count(".")
            out[row["case"].split("/")[1].removeprefix("bio-bio-"), row["quantity"]] = float(text.replace(".", "") if dots > 1 else text.replace(",", "."))
    return out


def rounded(number):
    """To a whole stage, at least one, halves upward."""
    return max(1, math.floor(number + 0.5))


class Plant:
    """The four units, for one way to fill what the thesis leaves open."""

    def __init__(self, case, wash=1.0, oil=1.0, reboiler=0.0, end=None, one=False, all_pairs=False, text=False, closes=False):
        self.case, self.day, self.one = case, case == "day", one
        x = self.x = printed()
        rows = [row for row in table("bio_bio_flows.tsv") if row["case"] == case]
        self.names = [row["substance"] for row in table("bio_bio_flows.tsv") if row["case"] == "design" and row["stream"] == "fresh"]
        cuts = {stream: [(r["substance"], float(r["boils_k"]), float(r["gravity"])) for r in rows if r["stream"] == stream and r["boils_k"] != "-"] for stream in ("wash", "oil")}
        self.mix = Blend(self.names, cuts["wash"], all_pairs=all_pairs)
        self.wide = Blend(self.names, cuts["wash"] + cuts["oil"], all_pairs=all_pairs)
        flow = {stream: {r["substance"]: float(r["flow"]) for r in rows if r["stream"] == stream} for stream in ("fresh", "wash", "oil", "copy of the design")}
        of = lambda stream, mix: np.array([flow[stream].get(name, 0.0) for name in mix.names])
        self.copy = flow["copy of the design"]
        self.fresh = of("fresh", self.mix) / 3.6
        # In the design flows. On the day shares, and the ratios of liquid to gas give the size.
        self.gasoline, self.oil = of("wash", self.mix) * wash, of("oil", self.wide) * oil
        if self.day:
            self.gasoline, self.oil = self.gasoline / 100 * x["day", "absorber_ratio"], self.oil / 100 * x["day", "second_absorber_ratio" + ("_in_the_text" if text else "")]
        else:
            self.gasoline, self.oil = self.gasoline / 3.6, self.oil / 3.6
        self.closes = closes
        if closes:  # Only so much gas at the compressor that the fuel gas can hold its nitrogen. Every stream shrinks alike.
            self.fresh = self.fresh * (x["day", "fuel_gas_flow"] * x["day", "fuel_gas_nitrogen"] / 100 / 3.6 / self.fresh[self.names.index("nitrogen")])
        place = {name: i for i, name in enumerate(self.mix.names)}
        self.groups = {group: [place[name] for name in names] for group, names in GROUPS.items()}
        self.heavy = [place[name] for name in HEAVIER] + list(range(len(self.names), len(self.mix.names)))
        middle = lambda tower: x["ideal-stages", f"{tower}_{end}"] / 100 if end else (x["ideal-stages", f"{tower}_least"] + x["ideal-stages", f"{tower}_most"]) / 200
        trays = x["design", "absorber_trays_upper"] + x["design", "absorber_trays_lower"]
        a, s = rounded(trays * middle("primary_absorber")), rounded(x["design", "stripper_trays"] * middle("primary_stripper"))
        self.n = {"absorber": 1 if one else a, "second_absorber": 1 if one else int(x["design", "second_absorber_stages"]), "stripper": 1 if one else s + 1}
        self.p = {}
        for unit, n in self.n.items():
            top, bottom = (x["design", f"{unit}_{e}_pressure"] * KG_CM2 for e in ("top", "bottom"))
            self.p[unit] = np.linspace(top, bottom, n) if n > 1 else np.array([(top + bottom) / 2])
        self.chill = {} if one else {rounded(tray / trays * a) - 1: x["design", f"cooler_{i}_out_temperature"] + ZERO for i, tray in enumerate(COOLERS, 1)}
        warm = lambda name: x["design", f"{name}_temperature"] + ZERO
        self.kelvin = {name: warm(name) for name in ("drum", "wash", "oil", "stripper_feed")}
        self.reboiler = x[case, "reboiler_temperature"] + ZERO + reboiler
        self.last = {}

    def settle(self, name, tower, t, v):
        try:
            if name not in self.last:
                raise ArithmeticError
            tower.run(*self.last[name], within=1e-9)
        except ArithmeticError:
            tower.run(t, v, within=1e-9)
        self.last[name] = tower.t, np.maximum(tower.v.sum(1), 1e-9), tower.x, tower.y
        return tower

    def lacks(self, up):
        """C5 and heavier, mol/s, that the debutanizers' gasolines have more of than wash and feeds bring. Below zero they bring more."""
        x = self.x
        gasolines = x["day", "gasoline_of_the_first_debutanizer"] + x["day", "gasoline_of_the_second_debutanizer"]
        return gasolines * (1 - x["day", "c4_in_the_gasolines"] / 100) / 3.6 - self.gasoline[self.heavy].sum() * up - self.fresh[self.heavy].sum()

    def around(self, z):
        """One round: what leaves the first absorber below and the stripper above."""
        mix, k, m = self.mix, self.kelvin, len(self.fresh)
        none, drum_p = np.zeros(m), self.x["design", "drum_pressure"] * KG_CM2
        self.passes = none
        if self.day:
            lacks = self.lacks(self.up.sum() if hasattr(self, "up") else 0.0)
            if lacks > 0 and hasattr(self, "up"):
                self.passes = self.gasoline * lacks / self.gasoline[self.heavy].sum()
        self.meets = self.fresh + z[:m] + z[m:] + self.passes
        share, liquid, vapor = mix.flash(k["drum"], drum_p, self.meets / self.meets.sum())
        self.up, self.down = share * self.meets.sum() * vapor, (1 - share) * self.meets.sum() * liquid
        self.wash = self.gasoline * (self.up.sum() if self.day else 1.0)
        n, p = self.n["absorber"], self.p["absorber"]
        feeds = [(0, none, self.wash, mix.joules(k["wash"], p[0], self.wash)), (n - 1, self.up, none, mix.joules(k["drum"], drum_p, self.up))]
        a = self.absorber = self.settle("absorber", Tower(mix, p, feeds, chill=self.chill), np.full(n, k["wash"] + 6), np.linspace(0.7, 0.95, n) * self.up.sum())
        n, p = self.n["stripper"], self.p["stripper"]
        if n == 1:
            share, liquid, vapor = mix.flash(self.reboiler, p[0], self.down / self.down.sum())
            self.stripped, self.bottoms = share * self.down.sum() * vapor, (1 - share) * self.down.sum() * liquid
        else:
            feed_w = mix.joules(k["stripper_feed"], p[0], self.down)
            self.preheat = feed_w - mix.joules(k["drum"], drum_p, self.down)
            tower = Tower(mix, p, [(0, none, self.down, feed_w)], close=("last at", self.reboiler))
            s = self.stripper = self.settle("stripper", tower, np.linspace(k["stripper_feed"] + 3, self.reboiler, n), np.full(n, 0.5 * self.down.sum()))
            self.stripped, self.bottoms = s.v[0], s.l[-1]
        return np.concatenate([a.l[-1], self.stripped])

    def run(self):
        """Plain rounds while the flows are far off, then Anderson's mixing. After it, the second absorber."""
        first = self.gasoline * (1.0 if not self.day else self.fresh.sum() * 0.7)
        z = np.concatenate([first + 0.4 * self.fresh, 0.3 * self.fresh]) + 1e-12
        scale = np.tile(self.fresh, 2) + 1e-3 * self.fresh.sum()
        points, moves = [], []
        for self.rounds in range(1, 161):
            to = self.around(z) + 1e-12
            move = to - z
            size = np.abs(move / scale).max()
            if size < 1e-10:
                break
            if size > 0.05:
                z = to
                continue
            points.append(z)
            moves.append(move)
            step = to
            if len(moves) > 1:
                changed = np.array([moves[-1] - q for q in moves[-7:-1]]).T
                went = np.array([points[-1] - q for q in points[-7:-1]]).T
                step = to - (went + changed) @ np.linalg.lstsq(changed, move, rcond=1e-10)[0]
            z = np.clip(step, 0.5 * to, 2.0 * to)
        else:
            raise ArithmeticError("the loop did not settle")
        gas = np.append(self.absorber.v[0], np.zeros(len(self.oil) - len(self.fresh)))
        self.washed_with = self.oil * (gas.sum() if self.day else 1.0)
        n, p, none, k = self.n["second_absorber"], self.p["second_absorber"], np.zeros(len(gas)), self.kelvin["oil"]
        feeds = [(0, none, self.washed_with, self.wide.joules(k, p[0], self.washed_with)), (n - 1, gas, none, self.wide.joules(self.absorber.t[0], self.p["absorber"][0], gas))]
        self.second = self.settle("second_absorber", Tower(self.wide, p, feeds), np.full(n, k + 6), np.linspace(0.9, 1.0, n) * gas.sum())
        return self

    def numbers(self):
        """Temperatures in °C, flows in kmol/h, contents in mol%, heats in MJ/h, and parts of the fresh feeds."""
        a, b, fuel = self.absorber, self.second, self.second.v[0]
        out = {"absorber_gas_temperature": a.t[0] - ZERO, "absorber_bottoms_temperature": a.t[-1] - ZERO, "second_absorber_gas_temperature": b.t[0] - ZERO,
               "second_absorber_oil_temperature": b.t[-1] - ZERO}
        for i, row in enumerate(sorted(self.chill), 1):
            out |= {f"cooler_{i}_in_temperature": a.t[row] - ZERO, f"cooler_{i}_heat": 3.6e-3 * a.taken[row]}
        if not self.one:
            out |= {"stripper_gas_temperature": self.stripper.t[0] - ZERO, "reboiler_heat": 3.6e-3 * self.stripper.given[-1], "preheater_heat": 3.6e-3 * self.preheat}
        for name, stream in (("absorber_bottoms", a.l[-1]), ("stripper_gas", self.stripped)):
            out |= {f"{name}_{group.replace(' ', '_').lower()}_part": stream[ix].sum() / self.fresh[ix].sum() for group, ix in self.groups.items()}
        flows = {"drum_gas": self.up, "drum_liquid": self.down, "absorber_gas": a.v[0], "absorber_bottoms": a.l[-1], "stripper_gas": self.stripped, "stripper_bottoms": self.bottoms,
                 "wash": self.wash, "oil": self.washed_with, "fuel_gas": fuel, "rich_oil": b.l[-1]}
        out |= {f"{name}_flow": 3.6 * stream.sum() for name, stream in flows.items()}
        c3, c4 = self.groups["C3"], self.groups["C4"]
        out |= {"fuel_gas_propylene": 100 * fuel[c3[0]] / fuel.sum(), "fuel_gas_propane": 100 * fuel[c3[1]] / fuel.sum(), "fuel_gas_c4": 100 * fuel[c4].sum() / fuel.sum(),
                "fuel_gas_c4_and_heavier": 100 * (fuel[c4].sum() + fuel[self.heavy[0]:].sum()) / fuel.sum(), "fuel_gas_nitrogen": 100 * fuel[self.names.index("nitrogen")] / fuel.sum()}
        for name, ix in (("c3", c3), ("c4", c4)):
            out |= {f"absorber_{name}_recovered": 100 * a.l[-1][ix].sum() / (self.up[ix].sum() + self.wash[ix].sum()),
                    f"second_absorber_{name}_recovered": 100 * b.l[-1][ix].sum() / (a.v[0][ix].sum() + self.washed_with[ix].sum()), f"stripper_bottoms_{name}": 3.6 * self.bottoms[ix].sum()}
        if self.day:
            out |= {"gasoline_lacking": 3.6 * self.lacks(self.up.sum()), "gasoline_past_the_absorber": 3.6 * self.passes.sum()}
        return {q: float(v) for q, v in out.items()}


def column(job):
    case, way = job
    return Plant(case, **WAYS[way]).run().numbers()


def rms(misses):
    return math.sqrt(sum(m * m for m in misses) / len(misses))


def score(columns):
    x = printed()
    rows = [row for row in table("bio_bio_flows.tsv")]
    fresh = Plant("design").fresh * 3.6
    for name, found in columns.items():
        case, _, way = name.partition("/")
        kelvin = [found[f"{q}_temperature"] - x[case, f"{q}_temperature"] for q in JUDGED[case] if f"{q}_temperature" in found]
        if case == "design":
            groups = Plant("design").groups
            there = {(r["stream"], r["substance"]): float(r["flow"]) / fresh[groups[r["substance"]]].sum() for r in rows if r["case"] == "design" and r["substance"] in GROUPS and r["stream"] not in ("fresh", "wash", "oil")}
            parts = [100 * (found[f"{s.replace(' ', '_')}_{g.replace(' ', '_').lower()}_part"] - there[s, g]) for s, g in there]
            print(f"{name:26}temperatures {rms(kelvin):7.3f} of 5 K, recycles {rms(parts):8.3f} of 10 in 100")
        else:
            contents = [found[f"fuel_gas_{q}"] - x["day", f"fuel_gas_{q}"] for q in CONTENTS]
            print(f"{name:26}temperatures {rms(kelvin):7.3f} of 5 K, fuel gas {100 * (found['fuel_gas_flow'] / x['day', 'fuel_gas_flow'] - 1):+7.2f} of 5 in 100, its contents {rms(contents):6.3f} of 1 mol%")


def streams(text):
    """The thesis's stream tables: for each column its number, its page's case, the 24 shares and the flow."""
    order = ["H2O", "O2", "N2", "CO", "CO2", "SO2", "SO3", "H2S", "H2", "C1", "=C2", "C2", "=C3", "C3", "=IC4", "=N1C4", "=T2C4", "=C2C4", "IC4", "NC4", "=1C5", "IC5", "NC5", "C6+"]
    alike = {"=N2C4": "=N1C4", "=TC4": "=T2C4", "=IC5": "=1C5"}
    number = r"\d+(?:,\d+)?"
    found = {}
    for page in text.split("\f"):
        for title, body in re.findall(r"(Tabla 7\.[1-5]\. Carga a URL en (?:IB|operación))(.*?)(?=Tabla 7\.[1-6]\.|\Z)", page, re.S):
            case, heads, shares, second = "design" if title.endswith("IB") else "day", None, {}, False
            for line in body.splitlines():
                words = line.split()
                if heads is None and len(words) > 1 and all(re.fullmatch(r"\d{3}", w) for w in words):
                    heads = words
                label = re.match(r"\s*(F \(kmol/h\)|=?\d?[A-Z]+\d*[A-Z]*\d*\+?)(?: Prod)?\s", line)
                numbers = re.findall(rf"(?<![\w,]){number}(?![\w,])", line)
                if not (heads and label and len(numbers) == len(heads)):
                    continue
                name = alike.get(label[1], label[1])
                if name == "NC4" and "NC4" not in shares and "=N1C4" not in shares and not second:
                    name, second = "=N1C4", True  # One table prints the first NC4, the olefin, without its sign.
                if name in shares and name == "=1C5":
                    raise ValueError(line)
                shares[name] = [float(n.replace(",", ".")) for n in numbers]
            if heads is None or set(order) - set(shares):
                raise ValueError(f"{title}: {sorted(set(order) - set(shares))}")
            for i, head in enumerate(heads):
                found[case, head] = {name: shares[name][i] for name in order}, shares["F (kmol/h)"][i]
    return found


def flows(thesis):
    """Calculate bio_bio_flows.tsv again from the thesis, as far as its tables go."""
    text = subprocess.run(["pdftotext", "-layout", str(thesis), "-"], check=True, capture_output=True, text=True).stdout
    found = streams(text)
    names = {"N2": "nitrogen", "CO": "carbon monoxide", "CO2": "carbon dioxide", "H2": "hydrogen", "H2S": "hydrogen sulfide", "C1": "methane", "=C2": "ethylene", "C2": "ethane", "=C3": "propylene",
             "C3": "propane", "=IC4": "isobutene", "=N1C4": "1-butene", "=T2C4": "trans-2-butene", "=C2C4": "cis-2-butene", "IC4": "isobutane", "NC4": "n-butane", "=1C5": "1-pentene",
             "IC5": "isopentane", "NC5": "n-pentane", "C6+": "n-hexane"}
    # What enters the drum. The propane and propylene of the reformer's plant go to the depropanizers, and water is left out of every stream.
    enters = {"design": ("553", "789", "790", "791", "792", "793"), "day": ("553", "790", "791", "792", "793", "794", "786")}
    rows, checked, worst = table("bio_bio_flows.tsv"), 0, 0.0
    kept = {(r["case"], r["stream"], r["substance"]): float(r["flow"]) for r in rows}
    wanted = {}
    for case, heads in enters.items():
        for short, name in names.items():
            wanted[case, "fresh", name] = sum(found[case, h][1] * found[case, h][0][short] / 100 for h in heads)
    short = {name: s for s, name in names.items()}
    for stream, head in (("wash", "452"), ("oil", "696")):
        shares, flow = found["design", head]
        whole = sum(shares[s] for s in names)
        for name in names.values():
            if name != "n-hexane":
                wanted["design", stream, name] = flow * shares[short[name]] / 100
                if stream == "oil":  # the same shares on the day, of what is left without water
                    wanted["day", stream, name] = 100 * shares[short[name]] / whole
                elif name in GROUPS["C4"] or (name not in HEAVIER):
                    wanted["day", stream, name] = 100 * shares[short[name]] / whole
    for stream, head in (("absorber bottoms", "678"), ("stripper gas", "686")):
        shares, flow = found["design", head]
        for group, members in GROUPS.items():
            wanted["design", stream, group] = flow * sum(shares[short[m]] for m in members) / 100
    for key, flow in wanted.items():
        if flow or key in kept:
            gap = max(abs(kept[key] - flow) - 5.1e-8, 0.0) / flow  # The table has seven decimals.
            worst, checked = max(worst, gap if gap == gap else math.inf), checked + 1
    left = [key for key in kept if key not in wanted and key[1] != "copy of the design"]
    cut = [key for key in left if key[2].startswith(("gasoline ", "cycle oil "))]
    print(f"{checked} flows calculated again from the thesis, largest difference {worst:.1e} of a flow; {len(cut)} cuts along a picture's curves, {len(left) - len(cut)} rows unexplained")
    # The cuts keep the moles that the thesis prints as C6+, and with the thesis's density they fill its volume.
    lumps = 0.0
    for stream, head in (("wash", "452"), ("oil", "696")):
        shares, flow = found["design", head]
        there = sum(f for (case, s, name), f in kept.items() if case == "design" and s == stream and name.startswith(("gasoline ", "cycle oil ")))
        lumps = max(lumps, abs(there / (flow * shares["C6+"] / 100) - 1))
    print(f"the cuts of both washes hold the printed moles of C6+ within {lumps:.1e}")
    return int(worst > 1e-6 or lumps > 1e-6 or len(left) != len(cut) or checked < 80)


def main():
    asked, against = sys.argv[1:], PLANT / "bio_bio_reference.tsv"
    if asked[:1] == ["--flows"]:
        return sys.exit(flows(asked[1]))
    if "--table" in asked:
        at = asked.index("--table")
        against = Path(asked[at + 1])
        del asked[at : at + 2]
    options, names = [a for a in asked if a.startswith("--")], [a for a in asked if not a.startswith("--")]
    every = {("" if way == "forecast" else f"{case}/{way}") or case: (case, way) for way in WAYS for case in ("design", "day") if case == "day" or way not in OF_THE_DAY}
    order = [name for name in every if (not names or name in names) and (options or name in ("design", "day"))]
    with ProcessPoolExecutor(max_workers=min(6, len(order))) as pool:
        columns = dict(zip(order, pool.map(column, [every[name] for name in order])))
    if "--score" in options:
        return score(columns)
    quantities = list(dict.fromkeys(q for found in columns.values() for q in found))
    if "--check" not in options:
        lines = ["\t".join([q, *(f"{columns[c][q]:.6f}" if q in columns[c] else "-" for c in order)]) for q in quantities]
        text = "\n".join(["\t".join(["quantity", *order]), *lines]) + "\n"
        if "--write" in options:
            assert len(order) == len(every), "a table with all columns"
            against.write_text(text, encoding="utf-8")
        else:
            sys.stdout.write(text)
        return None
    looked, apart, worst = 0, [0.0, 0.0], ["", ""]
    with open(against, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for row in rows:
        for c in order:
            there = columns[c].get(row["quantity"])
            if (row[c] == "-") != (there is None):
                raise ValueError(f"{row['quantity']} {c}")
            if there is not None:
                kept, looked = float(row[c]), looked + 1
                warm = row["quantity"].endswith("_temperature")
                # The table has six decimals.
                gap = abs(there - kept) if warm else max(abs(there - kept) - 5e-7, 0.0) / max(abs(kept), 1e-9)
                if not gap <= apart[warm]:
                    apart[warm], worst[warm] = gap if gap == gap else math.inf, f" at {row['quantity']} {c}"
    print(f"{looked} numbers in {len(order)} columns, largest difference {apart[1]:.1e} K{worst[1]} and {apart[0]:.1e} of a number{worst[0]}")
    return sys.exit(int(apart[1] > SAME or apart[0] > SAME_PART))


if __name__ == "__main__":
    main()
