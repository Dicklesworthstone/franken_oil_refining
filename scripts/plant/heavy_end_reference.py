#!/usr/bin/env python3
"""Foretell what boils above the end of a crude's assay and write tests/fixtures/plant/heavy_end_reference.tsv.

    python3 scripts/plant/heavy_end_reference.py [--check | --score | --published]

A second calculation for `crates/forl-assay/src/heavy_end.rs`. The law is Riazi's distribution as Tovar and others print it (2010, eq. 4). It is fitted to
the cuts of 37 crudes (`crude_cuts.tsv`) up to 360 °C and up to 490 °C and foretells what boils below 550 °C, which was measured. The rule by which it is
judged was written on the bead (RC-33.52) before the first fit. Leona and Merey print how their residues distil beyond the last narrow cut at 968 °F (`figures.tsv`,
cases `residue/…`): there the law is fitted to the narrow cuts, by volume. `--check` compares with the file. `--score` prints the rule's numbers.
`--published` prints them with B = 1.5 for every oil, as the paper has it. That was calculated after the answers were known.
"""
import re
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crude_cuts_reference import FIXTURES, family, table
from gaps import greatest  # noqa: E402

PATH = FIXTURES / "heavy_end_reference.tsv"
VOLUME = 520  # °C: 968 °F, the end of the narrow cuts of the two crudes whose shares are by volume
ZERO = 273.15
KNOWN, HIDDEN = (360, 490), 550  # °C
ALLOWED = {360: 3.0, 490: 1.0}  # in 100 of the crude's weight
COLDEST, POWERS = 150.0, (0.5, 5.0)  # K, B
PUBLISHED_POWER = 1.5
END_F, ALLOWED_VOLUME = 968, 4.0  # °F, in 100 of the crude's volume


def curve(crude):
    """°C and what boils below, as a share. What the cuts lack to 100 is gas."""
    ends, cuts = zip(*((high, y) for (_, high), y in crude["yield"].items()))
    above = np.append(np.cumsum(cuts[::-1])[::-1][1:], 0.0)
    return np.array([(end, 1 - a / 100) for end, a in zip(ends, above) if end is not None])


class Law:
    """x = 1 − exp(−(B/A)·((T − T0)/T0)^B)."""

    def __init__(self, start, a, b):
        self.start, self.a, self.b = start, a, b

    def share(self, kelvin):
        reduced = np.maximum((np.asarray(kelvin, float) - self.start) / self.start, 0.0)
        return -np.expm1(-self.b / self.a * reduced**self.b)

    @classmethod
    def fit(cls, points, powers=POWERS):
        """Least squares on the shares, from many starts. Also says how many different ends the starts found."""
        kelvin, share = points[:, 0] + ZERO, points[:, 1]

        def law(v):
            start, scale, b = v[0], np.exp(v[1]), v[2]
            return cls(start, b * (scale / start) ** b, b)

        low, high = [COLDEST, np.log(50.0), powers[0]], [kelvin[0], np.log(5000.0), powers[1]]
        ends = []
        for start in (170.0, 230.0, 290.0, 0.98 * kelvin[0]):
            for b in (0.9, 1.6, 3.0) if powers == POWERS else (sum(powers) / 2,):
                guess = [min(start, kelvin[0] - 1.0), np.log(400.0), b]
                found = least_squares(lambda v: law(v).share(kelvin) - share, guess, bounds=(low, high), x_scale=[100, 1, 1], xtol=1e-14, ftol=1e-14, gtol=1e-14)
                ends.append((found.cost, *found.x))
        ends.sort()
        best = ends[0]
        others = [e for e in ends if e[0] > best[0] * 1.001 + 1e-14]
        return law(best[1:]), np.sqrt(2 * best[0] / len(points)), len({round(e[1]) for e in others})


def straight(points, at):
    """Rival (a): on through the last point with the slope over the 100 K below it."""
    end, share = points[-1]
    slope = (share - np.interp(end - 100, points[:, 0], points[:, 1])) / 100
    return min(share + slope * (at - end), 1.0)


def mean_of_families(values, without=None):
    groups = {}
    for name, value in values.items():
        if without is None or family(name) != family(without):
            groups.setdefault(family(name), []).append(value)
    return np.mean([np.mean(v) for v in groups.values()])


def celsius(fahrenheit):
    return (fahrenheit - 32) / 1.8


def printed():
    """What the assay of Leona and Merey prints: case -> quantity -> value."""
    found = {}
    for line in (FIXTURES / "figures.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        case, quantity, value, *_ = line.split("\t")
        if case.split("/")[-1].split("-")[0] in ("leona", "merey"):
            found.setdefault(case, {})[quantity] = float(value.replace(",", "").lstrip("<"))
    return found


def volumes(crude, assay):
    """°C and the share of the volume that boils below, at the ends of the narrow cuts."""
    found = ((re.fullmatch(rf"(?:naphtha|crude)/{crude}-(\d+)", case), cut) for case, cut in assay.items())
    cuts = {int(number[1]): cut for number, cut in found if number}
    above, points = 0.0, []
    for number in sorted(cuts, reverse=True):
        if "cut_to" in cuts[number]:
            points.append((celsius(cuts[number]["cut_to"]), 1 - above / 100))
        above += cuts[number]["volume_yield"]
    return np.array(points[::-1])


def residue_points(crude, assay):
    """Residue, °F, and the share of the crude's volume that boils below, for the points of each residue."""
    for start in (650, 756, 862):
        residue = assay[f"residue/{crude}-{start}"]
        for part in (10, 30, 50, 70):
            if f"astm_{part}" in residue:
                yield start, residue[f"astm_{part}"], 1 - residue["volume_yield"] / 100 * (1 - part / 100)


def leona_below(at, assay):
    """The mean of what Leona's residues say boils below a temperature, of those whose points reach there."""
    found = []
    for start in (650, 756, 862):
        points = [(f, x) for s, f, x in residue_points("leona", assay) if s == start]
        if points[0][0] <= at <= points[-1][0]:
            found.append(np.interp(at, *zip(*points)))
    return np.mean(found) if found else None


def with_residues(powers=POWERS):
    assay = printed()
    leona_end = volumes("leona", assay)[-1, 1]
    for crude in ("leona", "merey"):
        points = volumes(crude, assay)
        law, misfit, other_ends = Law.fit(points, powers)
        yield from ((crude, q, v) for q, v in (("start_k", law.start), ("a", law.a), ("b", law.b), ("misfit", 100 * misfit), ("other_ends", other_ends), ("known", 100 * points[-1, 1])))
        for start, at, measured in residue_points(crude, assay):
            if at <= END_F:
                continue
            here = f"{start}@{at:.0f}"
            last = points[-1, 1]
            yield crude, f"law_{here}", 100 * law.share(celsius(at) + ZERO)
            yield crude, f"straight_{here}", 100 * straight(points, celsius(at))
            if crude == "merey":
                yield crude, f"others_{here}", 100 * (last + (1 - last) * (leona_below(at, assay) - leona_end) / (1 - leona_end))
            yield crude, f"measured_{here}", 100 * measured


def rows(powers=POWERS):
    curves = {name: curve(crude) for name, crude in table().items()}
    out = []
    for known in KNOWN:
        part = {}
        for name, points in curves.items():
            shares = dict(points)
            part[name] = (shares[HIDDEN] - shares[known]) / (1 - shares[known])
        for name, points in curves.items():
            used = points[points[:, 0] <= known]
            law, misfit, other_ends = Law.fit(used, powers)
            last = used[-1, 1]
            found = {
                "start_k": law.start, "a": law.a, "b": law.b, "misfit": 100 * misfit, "other_ends": other_ends,
                "law": 100 * law.share(HIDDEN + ZERO), "straight": 100 * straight(used, HIDDEN),
                "others": 100 * (last + (1 - last) * mean_of_families(part, without=name)), "measured": 100 * dict(points)[HIDDEN], "known": 100 * last,
            }
            out += [(known, name, quantity, value) for quantity, value in found.items()]
    return out + [(VOLUME, *row) for row in with_residues(powers)]


def score(found):
    for known in KNOWN:
        crudes = {}
        for k, name, quantity, value in found:
            if k == known:
                crudes.setdefault(name, {})[quantity] = value
        for guess in ("law", "straight", "others"):
            miss = {name: c[guess] - c["measured"] for name, c in crudes.items()}
            rms = np.sqrt(mean_of_families({n: m * m for n, m in miss.items()}))
            worst = max(miss, key=lambda n: abs(miss[n]))
            print(f"to {known} °C, {guess:8}: {rms:6.3f} in 100 (mean {mean_of_families(miss):+.3f}, worst {worst} {miss[worst]:+.2f}), allowed {ALLOWED[known]}")
        worst = max(crudes, key=lambda n: abs(crudes[n]["law"] - crudes[n]["measured"]))
        left = {g: np.sqrt(mean_of_families({n: (c[g] - c["measured"]) ** 2 for n, c in crudes.items() if n != worst})) for g in ("law", "straight", "others")}
        print(f"  without {worst}, looked at afterwards:", ", ".join(f"{g} {rms:.2f}" for g, rms in left.items()))
        ends = [n for n, c in crudes.items() if c["other_ends"]]
        corners = [n for n, c in crudes.items() if c["start_k"] < COLDEST + 0.01 or not POWERS[0] + 1e-6 < c["b"] < POWERS[1] - 1e-6]
        print(f"  misfit on known points at most {max(c['misfit'] for c in crudes.values()):.2f}; other ends: {ends}; in a corner: {corners}")
    two = {(name, quantity): value for known, name, quantity, value in found if known == VOLUME}
    for (name, quantity), value in two.items():
        guess, _, here = quantity.partition("_")
        if here and guess in ("law", "straight", "others") and "@" in here:
            measured = two[name, f"measured_{here}"]
            print(f"{name} residue {here} °F, {guess:8}: {value:.2f} for {measured:.2f} vol% ({value - measured:+.2f}), allowed {ALLOWED_VOLUME}")


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    # The solver wants a range, so B gets one of a billionth.
    found = rows((PUBLISHED_POWER - 1e-9, PUBLISHED_POWER + 1e-9) if mode == "--published" else POWERS)
    if mode in ("--score", "--published"):
        score(found)
    elif mode == "--check":
        old = [line.split("\t") for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [(int(k), n, q) for k, n, q, _ in old] == [(k, n, q) for k, n, q, _ in found]
        apart = greatest(abs(float(v) - new) / (1.0 if q == "start_k" else 0.01) for (*_, q, v), (*_, new) in zip(old, found))
        print(f"{len(old)} rows, largest difference {apart:.2g} of what is allowed")
        sys.exit(int(apart > 0.05))
    elif not mode:
        lines = ["known_c\tcrude\tquantity\tvalue", *(f"{k}\t{n}\t{q}\t{v:.7g}" for k, n, q, v in found)]
        PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(len(found), "rows")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
