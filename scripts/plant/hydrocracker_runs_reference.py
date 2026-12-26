#!/usr/bin/env python3
"""Fit a rate law to the 2022 runs of the residue hydrocracker in Burgas and foretell those of 2023 (RC-33.23). Writes
tests/fixtures/plant/hydrocracker_runs_reference.tsv.

    python3 scripts/plant/hydrocracker_runs_reference.py [--check | --score]

The unit has two ebullated beds in series. Each is taken as a stirred tank at its own temperature with half of the time 1/LHSV:
    x_in - x_out = k0 exp(-E/RT) t x_out^n
with x the residue that is left, as a share of what came in. k0, E and n are fitted to the conversion of the 39 dated runs of 2022, and so
are the three constants of the rival, a straight line in space velocity and mean temperature. The other rival copies the last run of 2022.

`--check` compares with the table, `--score` prints the verdict and the variants, and without either the table is written.
"""
import csv
import sys
from pathlib import Path

import numpy as np
from gaps import greatest

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
PATH = PLANT / "hydrocracker_runs_reference.tsv"
R = 8.31446261815324
MIDDLE = 698.15  # K. The rate is fitted at 425 °C, inside the runs, so that it does not run along with E
AUTHORS = (np.log(4.42875e15) - 215_000 / (R * MIDDLE), 215.0, 1.59)  # plug flow, fitted by them to the 40 runs of the second paper
EARLIER = (-365.0, -113.3653, 1.079446)  # equation 6 of the first paper, which the journal received on 23 February 2023

with open(PLANT / "hydrocracker_runs.tsv", encoding="utf-8") as f:
    ROWS = list(csv.DictReader(f, delimiter="\t"))


class Runs:
    """Columns of some rows of the table, in shares and kelvin."""

    def __init__(self, keep):
        self.rows = [r for r in ROWS if keep(r)]
        self.lhsv, self.mean_c, self.conversion = (self.column(c) for c in ("lhsv", "wabt_c", "conversion"))
        beds = [self.mean_c if any(r[c] == "-" for r in self.rows) else self.column(c) for c in ("bed_1_c", "bed_2_c")]
        self.beds = np.stack(beds) + 273.15

    def column(self, name):
        return np.array([float(r[name]) for r in self.rows])


OLD = Runs(lambda r: r["row"][0] == "A" and r["date"].startswith("2022"))
NEW = Runs(lambda r: r["row"][0] == "B" and r["date"].startswith("2023"))
UNDATED = Runs(lambda r: r["date"] == "-")
LAW = ("ln_rate_425", "activation_kj_mol", "order")


def tank(x, strength, order):
    """What is left after a stirred tank: x_out + strength x_out^order = x."""
    low, high = np.zeros_like(x), x.copy()
    for _ in range(60):
        middle = (low + high) / 2
        above = middle + strength * middle**order > x
        low, high = np.where(above, low, middle), np.where(above, middle, high)
    return (low + high) / 2


def two_tanks(p, lhsv, beds):
    x = np.ones_like(lhsv)
    for bed in beds:
        x = tank(x, np.exp(p[0] - p[1] * 1000 / R * (1 / bed - 1 / MIDDLE)) / (2 * lhsv), p[2])
    return x


def one_tank(p, lhsv, beds):
    mean = beds.mean(axis=0)
    return tank(np.ones_like(lhsv), np.exp(p[0] - p[1] * 1000 / R * (1 / mean - 1 / MIDDLE)) / lhsv, p[2])


def plug_flow(p, lhsv, beds):
    mean = beds.mean(axis=0)
    done = np.exp(p[0] - p[1] * 1000 / R * (1 / mean - 1 / MIDDLE)) / lhsv
    if abs(p[2] - 1) < 1e-9:
        return np.exp(-done)
    return np.maximum(1 + (p[2] - 1) * done, 1e-12) ** (1 / (1 - p[2]))


def law(p, runs, reactor=two_tanks, lhsv=None):
    """Conversion in percent."""
    return 100 * (1 - reactor(p, runs.lhsv if lhsv is None else lhsv, runs.beds))


def least_squares(misses, start):
    """Levenberg and Marquardt's way to the smallest sum of squares, with derivatives by differences."""
    p, damping = np.array(start, dtype=float), 1e-3
    r = misses(p)
    for _ in range(200):
        steps = 1e-5 * np.maximum(np.abs(p), 0.1)
        jacobian = np.stack([(misses(p + s * e) - misses(p - s * e)) / (2 * s) for s, e in zip(steps, np.eye(len(p)))], axis=1)
        normal, slope = jacobian.T @ jacobian, jacobian.T @ r
        while True:
            move = np.linalg.solve(normal + damping * np.diag(np.diag(normal)), slope)
            trial = misses(p - move)
            if np.isfinite(trial).all() and trial @ trial <= r @ r:
                break
            damping *= 10
            if damping > 1e12:
                return p
        p, r, damping = p - move, trial, max(damping / 10, 1e-12)
        if np.max(np.abs(move) / np.maximum(np.abs(p), 0.1)) < 1e-10:
            return p
    sys.exit("the fit does not settle")


def fit(runs, truth, reactor=two_tanks, order=None, lhsv=None, start=(-2.5, 200.0, 1.5)):
    if order is None:
        return least_squares(lambda p: law(p, runs, reactor, lhsv) - truth, start)
    return np.append(least_squares(lambda p: law((*p, order), runs, reactor, lhsv) - truth, start[:2]), order)


def line(runs, truth):
    """Constant, slope in space velocity and slope in mean temperature."""
    return np.linalg.lstsq(np.stack([np.ones_like(runs.lhsv), runs.lhsv, runs.mean_c], axis=1), truth, rcond=None)[0]


def on_line(c, runs):
    return c[0] + c[1] * runs.lhsv + c[2] * runs.mean_c


def rms(v):
    return float(np.sqrt(np.mean(np.square(v))))


STEP = NEW.mean_c < 410


def compare(name, found, truth, beside=""):
    cold = f"{found[STEP].mean():.2f}" if np.ndim(found) else f"{found:.2f}"
    print(f"   {name:<44}{rms(found - truth):6.2f}   at 405 °C {cold} against {truth[STEP].mean():.2f}{beside}")


def reach(best, truth):
    """The range of each constant within which the sum of squares grows by a tenth, the others fitted anew."""
    least = np.sum((law(best, OLD) - truth) ** 2)

    def excess(i, value):
        rest = [k for k in range(3) if k != i]

        def full(q):
            p = np.empty(3)
            p[rest], p[i] = q, value
            return law(p, OLD) - truth

        q = least_squares(full, best[rest])
        return np.sum(full(q) ** 2) / least - 1.1

    for i, name in enumerate(LAW):
        ends = []
        for sign in (-1, 1):
            near, far = 0.0, 0.05 * abs(best[i])  # up to an end that is truly outside
            while excess(i, best[i] + sign * far) < 0:
                near, far = far, 1.6 * far
                assert far < 50 * max(1.0, abs(best[i])), f"{name} has no end"
            for _ in range(18):
                middle = (near + far) / 2
                near, far = (middle, far) if excess(i, best[i] + sign * middle) < 0 else (near, middle)
            ends.append(best[i] + sign * near)
        print(f"   {name:<20}{best[i]:9.4f}   {ends[0]:.3f} to {ends[1]:.3f}")


def score():
    truth, old = NEW.conversion, OLD.conversion
    best, straight = fit(OLD, old), line(OLD, old)
    print(f"part 1: fitted to {len(OLD.lhsv)} runs of 2022, typical miss there {rms(law(best, OLD) - old):.2f}, of the line {rms(on_line(straight, OLD) - old):.2f}")
    print("   constants, and how far each can go before the sum of squares grows by a tenth:")
    reach(best, old)
    for start in ((-3.0, 100.0, 1.0), (-1.0, 300.0, 2.5)):
        assert np.allclose(fit(OLD, old, start=start), best, rtol=1e-5), "another start gives another law"
    print(f"   line: {straight[0]:.2f} {straight[1]:+.2f} LHSV {straight[2]:+.4f} T")
    print(f"parts 2 to 4: typical miss over the {len(truth)} runs of 2023, and the mean at the five cool ones")
    compare("the law, two tanks", law(best, NEW), truth)
    compare("straight line", on_line(straight, NEW), truth)
    compare("copy of the last run of 2022", old[-1], truth)
    low = OLD.lhsv.min()
    print(f"   {np.sum(NEW.lhsv < low)} of the {len(truth)} runs have a lower space velocity than any of 2022 ({low}), {np.sum((NEW.lhsv < low) & ~STEP)} of them are warm")
    print("   by month:")
    for month in sorted({r["date"][:7] for r in NEW.rows}):
        m = np.array([r["date"][:7] == month for r in NEW.rows])
        print(f"      {month}: {m.sum()} runs, plant {truth[m].mean():.1f}, law {law(best, NEW)[m].mean():.1f}, line {on_line(straight, NEW)[m].mean():.1f}")
    print("part 6: variants")
    for name, reactor, order in (("plug flow", plug_flow, None), ("one tank", one_tank, None), ("two tanks, first order", two_tanks, 1.0), ("plug flow, first order", plug_flow, 1.0)):
        p = fit(OLD, old, reactor, order)
        compare(f"{name}", law(p, NEW, reactor), truth, f"   E {p[1]:.0f}, n {p[2]:.2f}")
    rounded = np.round(OLD.lhsv + 1e-9, 2)
    p = fit(OLD, old, lhsv=rounded)
    compare("two tanks, space velocity to two digits", law(p, NEW), truth, f"   E {p[1]:.0f}, n {p[2]:.2f}")
    kept = OLD.beds
    OLD.beds = np.stack([OLD.mean_c, OLD.mean_c]) + 273.15
    p = fit(OLD, old)
    OLD.beds = kept
    compare("two tanks, both at the mean temperature", law(p, NEW), truth, f"   E {p[1]:.0f}, n {p[2]:.2f}")
    compare("the authors' law, fitted to 2023 as well", law(AUTHORS, NEW, plug_flow), truth)
    late = np.array([r["date"] > "2023-02-23" for r in NEW.rows])
    print(f"   added after the first calculation: the {late.sum()} runs after the first paper was sent in. Its own line {rms(on_line(EARLIER, NEW)[late] - truth[late]):.2f}, "
          f"the law {rms((law(best, NEW) - truth)[late]):.2f}, our line {rms((on_line(straight, NEW) - truth)[late]):.2f}")
    p = fit(NEW, truth)
    compare("two tanks fitted to 2023 itself", law(p, NEW), truth, f"   E {p[1]:.0f}, n {p[2]:.2f}")
    print("   without a date: plant", UNDATED.conversion, "law", law(best, UNDATED).round(1), "line", on_line(straight, UNDATED).round(1))
    print("part 7: products as straight lines in the conversion, set on 12 runs of 2022, typical miss of 2023; copy; with the plant's own conversion")
    twelve = Runs(lambda r: r["row"][0] == "B" and r["date"].startswith("2022"))
    for q in ("gas", "naphtha", "diesel", "vacuum_gas_oil", "vacuum_bottoms", "hydrogen_sulfide"):
        slope, start = np.polyfit(twelve.conversion, twelve.column(q), 1)
        v = NEW.column(q)
        print(f"   {q:<18}{rms(start + slope * law(best, NEW) - v):6.2f} {rms(twelve.column(q)[-1] - v):6.2f} {rms(start + slope * truth - v):6.2f}   at 405 °C {(start + slope * law(best, NEW))[STEP].mean():.1f} against {v[STEP].mean():.1f}")
    metals_old, metals = OLD.column("metals_removal"), NEW.column("metals_removal")
    p, c = fit(OLD, metals_old), line(OLD, metals_old)
    print(f"part 8: metals removal, E {p[1]:.0f} kJ/mol, order {p[2]:.2f}; typical miss in 2022 {rms(law(p, OLD) - metals_old):.2f}, of the line {rms(on_line(c, OLD) - metals_old):.2f}")
    compare("the law", law(p, NEW), metals)
    compare("straight line", on_line(c, NEW), metals)
    compare("copy", metals_old[-1], metals)
    # The papers disagree about two of the runs that both print: 39.4 or 50.0 on 11 April, 97.9 or 90.0 on 28 November 2022.
    second = {r["date"]: float(r["metals_removal"]) for r in ROWS if r["row"][0] == "B"}
    other = np.array([second.get(r["date"], v) for r, v in zip(OLD.rows, metals_old)])
    print(f"   with the second paper's values for {np.sum(other != metals_old)} runs: the law {rms(law(fit(OLD, other), NEW) - metals):.2f}, the line {rms(on_line(line(OLD, other), NEW) - metals):.2f}, copy {rms(other[-1] - metals):.2f}")
    print("part 9: correlation of the law's miss in conversion with the feed, 27 runs of 2023")
    fed = np.array([r["feed_density"] != "-" for r in NEW.rows])
    left = (truth - law(best, NEW))[fed]
    for q in ("feed_density", "feed_watson", "feed_c5_asphaltenes", "feed_c7_asphaltenes", "feed_sulfur", "recycle", "slurry_oil"):
        v = np.array([float(r[q]) for r, f in zip(NEW.rows, fed) if f])
        print(f"   {q:<22}{np.corrcoef(left, v)[0, 1]:+.2f}")


def rows():
    best, straight = fit(OLD, OLD.conversion), line(OLD, OLD.conversion)
    yield ("constant", *LAW, *best)
    yield ("constant", "line", "per_lhsv", "per_c", *straight)
    for runs in (OLD, NEW, UNDATED):
        for r, a, b in zip(runs.rows, law(best, runs), on_line(straight, runs)):
            yield ("run", r["row"], "-", "-", a, b, float(r["conversion"]))


if __name__ == "__main__":
    if "--score" in sys.argv[1:]:
        score()
        sys.exit()
    found = list(rows())
    if "--check" in sys.argv[1:]:
        kept = [k.split("\t") for k in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:4] for k in kept] == [list(r[:4]) for r in found]
        worst = greatest(abs(a - float(b)) for new, old in zip(found, kept) for a, b in zip(new[4:], old[4:]))
        print(f"{len(found)} rows, largest difference {worst:.1e}")
        sys.exit(1 if not worst <= 2e-5 else 0)
    head = ("kind", "name", "second_name", "third_name", "first", "second", "third")
    PATH.write_text("\n".join(["\t".join(head)] + ["\t".join([*r[:4], *(f"{v:.6f}" for v in r[4:])]) for r in found]) + "\n", encoding="utf-8")
    print(f"wrote {len(found)} rows")
