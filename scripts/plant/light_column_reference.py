#!/usr/bin/env python3
"""The second calculation of a column for light hydrocarbons, tray by tray (RC-33.42 to RC-33.44). It gave the forecasts that were posted on the beads
before their answers were read.

    python3 scripts/plant/light_column_reference.py [--check | --score | --after | --pure | --records PACKAGE]

The columns are the dehexanizer of the refinery in Porvoo, a debutanizer in its test run of 27 August 2001, and the two product columns behind the
reformer that Pashikanti followed (2011). From trays, pressures, feed, distillate
and reflux the script foretells temperatures and both products. Vapor and liquid follow the equation of state of Peng and Robinson, with nothing
fitted; each tray gets as far towards equilibrium as O'Connell's correlation says, and Pashikanti's are stages in equilibrium. Without an option it
prints the forecasts.

`--check` compares them with light_column_forecast.tsv, light_column_second_forecast.tsv and light_column_reformer_forecast.tsv. `--score` sets them against the printed answers by the
beads' rules. `--after` shows what was looked at once the answers were known; none of that is a forecast. `--pure` holds the equation against
measured boiling points and heats of vaporization. `--records` prints hydrocarbons.tsv from the archive of the Python package `chemicals` 1.5.2.
The script writes no file.
"""
import csv
import io
import math
import sys
import tarfile
from functools import cache
from pathlib import Path

import numpy as np

PLANT = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
R, ZERO, STANDARD, ATMOSPHERE = 8.31446261815324, 273.15, 298.15, 101325.0
CARBON, HYDROGEN = 12.011e-3, 1.008e-3  # kg/mol
BAR = (1, 2, 5, 20, 26)  # where boiling points are compared
COLDEST, HOTTEST = 230.0, 620.0  # the range of FORL's substances, K
# Name, CAS number, carbon, hydrogen, and whose viscosity stands in where the atlas has none.
SUBSTANCES = {
    "hydrogen": ("1333-74-0", 0, 2), "methane": ("74-82-8", 1, 4), "ethane": ("74-84-0", 2, 6), "propane": ("74-98-6", 3, 8), "isobutane": ("75-28-5", 4, 10), "n-butane": ("106-97-8", 4, 10), "isopentane": ("78-78-4", 5, 12),
    "n-pentane": ("109-66-0", 5, 12), "cyclopentane": ("287-92-3", 5, 10), "2,2-dimethylbutane": ("75-83-2", 6, 14), "2,3-dimethylbutane": ("79-29-8", 6, 14),
    "2-methylpentane": ("107-83-5", 6, 14), "3-methylpentane": ("96-14-0", 6, 14), "n-hexane": ("110-54-3", 6, 14),
    "methylcyclopentane": ("96-37-7", 6, 12), "benzene": ("71-43-2", 6, 6), "cyclohexane": ("110-82-7", 6, 12),
    "2-methylhexane": ("591-76-4", 7, 16, "n-heptane"), "trans-1,2-dimethylcyclopentane": ("822-50-4", 7, 14, "methylcyclohexane"),
    "trans-1,3-dimethylcyclopentane": ("1759-58-6", 7, 14, "methylcyclohexane"), "3-methylhexane": ("589-34-4", 7, 16, "n-heptane"),
    "n-heptane": ("142-82-5", 7, 16), "methylcyclohexane": ("108-87-2", 7, 14), "toluene": ("108-88-3", 7, 8),
    "2-methylheptane": ("592-27-8", 8, 18, "n-octane"), "3-methylheptane": ("589-81-1", 8, 18, "n-octane"), "n-octane": ("111-65-9", 8, 18),
    "n-propylcyclopentane": ("2040-96-2", 8, 16), "ethylbenzene": ("100-41-4", 8, 10), "p-xylene": ("106-42-3", 8, 10), "m-xylene": ("108-38-3", 8, 10),
    "o-xylene": ("95-47-6", 8, 10), "1,2,4-trimethylbenzene": ("95-63-6", 9, 12), "1,2,4,5-tetramethylbenzene": ("95-93-2", 10, 14), "n-nonane": ("111-84-2", 9, 20), "n-decane": ("124-18-5", 10, 22),
    "n-undecane": ("1120-21-4", 11, 24), "ethylcyclohexane": ("1678-91-7", 8, 16), "n-propylcyclohexane": ("1678-92-8", 9, 18),
    "n-butylcyclohexane": ("1678-93-9", 10, 20),
}
# Under these numbers the package's table of McGarry's equations holds ethylbenzene and butylbenzene, by name and by critical point.
MISLABELLED = {"1678-91-7", "1678-93-9"}


def table(name):
    with open(PLANT / name, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


@cache
def substances():
    return {row["substance"]: row for row in table("hydrocarbons.tsv")}


def constants(name):
    """Carbon, hydrogen; critical temperature, pressure and acentric factor (Yaws' collection); heat capacity of the ideal gas (TRC, 1994); viscosity of
    the liquid (VDI Heat Atlas, 2010); and the critical data of the PSRK table. All as the package tabulates them."""
    row = substances()[name]
    read = lambda *columns: tuple(math.nan if row[c] == "-" else float(row[c]) for c in columns)
    psrk = None if row["psrk_k"] == "-" else read("psrk_k", "psrk_pa", "psrk_acentric")
    return (int(row["carbon"]), int(row["hydrogen"]), read("critical_k", "critical_pa", "acentric"), read(*(f"a{i}" for i in range(8))), read(*"ABCDE"), psrk)


class Mixture:
    """Peng and Robinson's equation for a list of substances. Arrays have one row per state and one column per substance."""

    def __init__(self, names, psrk=False):
        """`psrk` takes the critical data of that table where it has the substance."""
        data = [constants(n) for n in names]
        self.names = list(names)
        self.kg_mol = np.array([c * CARBON + h * HYDROGEN for c, h, *_ in data])
        self.tc, self.pc, self.w = np.array([d[5] if psrk and d[5] else d[2] for d in data]).T
        self.k = 0.37464 + 1.54226 * self.w - 0.26992 * self.w ** 2
        self.a0 = 0.45724 * (R * self.tc) ** 2 / self.pc
        self.b = 0.07780 * R * self.tc / self.pc
        self.gas = np.array([d[3] for d in data]).T
        self.thick = np.array([d[4] for d in data]).T
        self.zero = self.gas_enthalpy(np.array([STANDARD]))[0]

    def gas_enthalpy(self, t):
        """J/mol of the ideal gas, from the closed integral of the TRC's heat capacity."""
        t = np.asarray(t, float)[:, None]
        a0, a1, a2, a3, a4, a5, a6, a7 = self.gas
        y = np.where(t > a7, (t - a7) / (t + a6), 0.0)
        s = 1 / (1 - y)
        h = (a6 + a7) * ((2 * a3 + 8 * a4) * np.log(1 - y) + (a3 * (1 + s) + a4 * (7 + s)) * y
                         + a4 * (3 * y ** 2 + 5 / 3 * y ** 3 + y ** 4 + 0.6 * y ** 5 + y ** 6 / 3) + (a4 - a5 / (a6 + a7) ** 2) * y ** 7 / 7)
        return R * (a0 * t + a1 * np.exp(-a2 / t) / a2 + h)

    def phase(self, t, p, x, liquid):
        """Logarithm of each fugacity coefficient, and the enthalpy in J/mol above the ideal gas at 25 °C."""
        t, p = np.asarray(t, float), np.asarray(p, float)
        root = 1 + self.k * (1 - np.sqrt(t[:, None] / self.tc))
        q = np.sqrt(self.a0) * root  # square root of each substance's attraction
        slope = -np.sqrt(self.a0) * self.k * np.sqrt(t[:, None] / self.tc) / (2 * t[:, None])
        qm, dqm, bm = (x * q).sum(1), (x * slope).sum(1), (x * self.b).sum(1)
        rt = R * t
        A, B = qm ** 2 * p / rt ** 2, bm * p / rt
        z = self.root(A, B, liquid)
        s = math.sqrt(2)
        log = np.log((z + (1 + s) * B) / (z + (1 - s) * B)) / (2 * s * B)
        lnphi = (self.b / bm[:, None]) * (z - 1)[:, None] - np.log(z - B)[:, None] - (A * log)[:, None] * (2 * q / qm[:, None] - self.b / bm[:, None])
        # H - H(ideal) = RT (Z - 1) + (T a' - a) / (2 sqrt 2 b) ln(...)
        departure = rt * (z - 1) + (2 * t * qm * dqm - qm ** 2) * p / rt * log
        return lnphi, (x * (self.gas_enthalpy(t) - self.zero)).sum(1) + departure

    @staticmethod
    def root(a, b, liquid):
        """Smallest root of the cubic above b for a liquid, largest for a vapor: Cardano's solution, and three of Newton's steps against its rounding."""
        c2, c1, c0 = b - 1, a - 3 * b * b - 2 * b, -(a * b - b * b - b ** 3)
        p, q = c1 - c2 ** 2 / 3, 2 * c2 ** 3 / 27 - c2 * c1 / 3 + c0
        inside = q ** 2 / 4 + p ** 3 / 27
        one = np.cbrt(-q / 2 + np.sqrt(np.maximum(inside, 0))) + np.cbrt(-q / 2 - np.sqrt(np.maximum(inside, 0)))
        size = np.sqrt(np.maximum(-p / 3, 1e-60))
        angle = np.arccos(np.clip(-q / 2 / size ** 3, -1, 1)) / 3
        three = np.array([2 * size * np.cos(angle - 2 * math.pi * i / 3) for i in range(3)])
        z = np.where(inside > 0, one, three) - c2 / 3
        z = np.where(z > b, z, np.nan)
        z = np.nanmin(z, axis=0) if liquid else np.nanmax(z, axis=0)
        for _ in range(3):
            slope = (3 * z + 2 * c2) * z + c1
            z = z - np.where(slope == 0, 0, (((z + c2) * z + c1) * z + c0) / np.where(slope == 0, 1, slope))
        return z

    def volume(self, t, p, x, liquid):
        """Compressibility of one phase."""
        q = x @ (np.sqrt(self.a0) * (1 + self.k * (1 - np.sqrt(t / self.tc))))
        return self.root(np.array([q ** 2 * p / (R * t) ** 2]), np.array([x @ self.b * p / (R * t)]), liquid)[0]

    def ratio(self, t, p, x, y):
        """Equilibrium constants between a liquid x and a vapor y."""
        return np.exp(self.phase(t, p, x, True)[0] - self.phase(t, p, y, False)[0])

    def boil(self, p, x, t=350.0, dew=False):
        """Temperature at which a liquid x starts to boil, or a vapor starts to condense, and what the other phase holds."""
        x = x / x.sum()
        other = x.copy()
        pa = np.array([p])
        for _ in range(500):
            k = self.ratio(np.array([t]), pa, *((other[None], x[None]) if dew else (x[None], other[None])))[0]
            new = x / k if dew else x * k
            miss = math.log(new.sum())
            dense, thin = (self.volume(t, p, c, side) for c, side in (((other, True), (x, False)) if dew else ((x, True), (other, False))))
            if thin - dense < 1e-6:  # the equation knows one phase only, which is the liquid as long as it is dense
                other, t = x.copy(), t + (5.0 if thin < 0.3 else -5.0)
                continue
            step = -miss / 0.035 * (-1 if dew else 1)  # vapor pressures double every 20 K
            other, t = new / new.sum(), t + max(-20.0, min(20.0, step))
            if abs(miss) < 1e-13:
                return t, other
        raise ArithmeticError("no boiling point")

    def flash(self, t, p, z):
        """Vapor's share, liquid and vapor of a feed."""
        ta, pa = np.array([t]), np.array([p])
        k = self.pc / p * np.exp(5.373 * (1 + self.w) * (1 - self.tc / t))
        for _ in range(2000):
            f = lambda v: (z * (k - 1) / (1 + v * (k - 1))).sum()
            if f(0.0) <= 0:
                v = 0.0
            elif f(1.0) >= 0:
                v = 1.0
            else:
                lo, hi = 0.0, 1.0
                for _ in range(80):
                    v = (lo + hi) / 2
                    lo, hi = (v, hi) if f(v) > 0 else (lo, v)
            x = z / (1 + v * (k - 1))
            y = k * x
            new = self.ratio(ta, pa, (x / x.sum())[None], (y / y.sum())[None])[0]
            if np.abs(np.log(new / k)).max() < 1e-13:
                break
            k = new
        else:
            raise ArithmeticError("no flash")
        return v, x / x.sum(), y / y.sum()

    def viscosity(self, t, x):
        """Mole average of the liquids' viscosities, Pa s."""
        a, b, c, d, e = self.thick
        r = (c - t) / (t - d)
        return float((x * e * np.exp(a * np.cbrt(r) + b * r * np.cbrt(r))).sum())


class Column:
    """Trays count from the bottom, as the drawing counts them. Flows in mol/s, and row 0 of every array is the top tray."""

    def __init__(self, mix, trays, feed_tray, top_pa, bottom_pa, feed_kg_s, feed_k, feed_w, distillate_kg_s, reflux_kg_s, reflux_k, before_pa=None, leaves_kg_s=0.0, condenser_pa=None, feed_j=None):
        """`before_pa` is the pressure before the feed's valve, where its temperature was measured. Without it the feed has that temperature on its tray.
        Without `reflux_k` the condenser is as cold as it must be to leave `leaves_kg_s` as vapor. `distillate_kg_s` is vapor and liquid together.
        `feed_j` is the heat of a mole of feed where that is known instead, and the feed is then no warmer than `feed_k`."""
        self.mix, self.trays, self.at = mix, trays, trays - feed_tray
        self.p = np.append(top_pa + (bottom_pa - top_pa) * np.arange(trays) / (trays - 1), bottom_pa)  # the reboiler stands at the lowest tray's pressure
        moles = feed_w / feed_w.sum() * feed_kg_s / mix.kg_mol
        self.feed, self.z = moles.sum(), moles / moles.sum()
        joules = self.heat(feed_k, before_pa or self.p[self.at])[0] if feed_j is None else feed_j
        self.feed_k, share, self.x_feed, self.y_feed = self.throttle(joules, self.p[self.at], feed_k)
        self.vapor, self.feed_j_s, self.share = share * self.feed, self.feed * joules, share
        self.d_kg, self.r_kg, self.reflux_k, self.T = distillate_kg_s, reflux_kg_s, reflux_k, None
        self.leaves_kg, self.p0, self.cooled = leaves_kg_s, condenser_pa or self.p[0], None

    def heat(self, kelvin, pascal):
        """J in a mole of feed with the phases that it has at a temperature and pressure."""
        share, x, y = self.mix.flash(kelvin, pascal, self.z)
        one = lambda c, liquid: self.mix.phase([kelvin], [pascal], c[None], liquid)[1][0]
        return (1 - share) * one(x, True) + share * one(y, False), share, x, y

    def throttle(self, joules, pascal, kelvin):
        """Temperature and phases of the feed once it has come down to a pressure and kept its heat."""
        low, high = 200.0, kelvin + 1.0
        for _ in range(200):
            middle = (low + high) / 2
            low, high = (middle, high) if self.heat(middle, pascal)[0] < joules else (low, middle)
            if high - low < 1e-12 * high:
                break
        return (middle, *self.heat(middle, pascal)[1:])

    def cool(self, z):
        """The condenser is one more stage in equilibrium: its temperature, the vapor's share, and what liquid and vapor hold."""
        mix = self.mix
        if self.reflux_k is not None:
            return (self.reflux_k, *mix.flash(self.reflux_k, self.p0, z))
        part = lambda y: self.leaves_kg / (y @ mix.kg_mol) * (z @ mix.kg_mol) / (self.d_kg + self.r_kg)
        if self.cooled is None:
            low, high = COLDEST, mix.boil(self.p0, z, dew=True)[0]
            while high - low > 1e-3:
                middle = (low + high) / 2
                low, high = (middle, high) if mix.flash(middle, self.p0, z)[0] <= part(z) else (low, middle)
            self.cooled = (high, *mix.flash(high, self.p0, z))
        t, old, x, y = self.cooled
        for _ in range(3000):
            share, k = part(y), mix.ratio([t], [self.p0], x[None], y[None])[0]
            x = z / (1 + share * (k - 1))
            y = k * x
            miss = math.log(y.sum() / x.sum())
            t, x, y = t - max(-8.0, min(8.0, miss / 0.03)), x / x.sum(), y / y.sum()
            if abs(miss) < 1e-13 and abs(share - old) < 1e-13:
                return t, share, x, y
            old = share
        raise ArithmeticError("the condenser did not settle")

    def guess(self):
        """Light above, heavy below, the feed's composition everywhere."""
        mix, n, F, top, left = self.mix, self.trays, self.feed, np.zeros(len(self.z)), self.d_kg
        for i in np.argsort(mix.tc):
            top[i] = min(self.z[i] * F, left / mix.kg_mol[i])
            left -= top[i] * mix.kg_mol[i]
        t_top, t_bottom = mix.boil(self.p[0], top + 1e-9, dew=True)[0], mix.boil(self.p[-1], self.z * F - top + 1e-9)[0]
        x = np.tile(self.z, (n + 1, 1))
        D = top.sum()
        self.first_overhead = (top + 1e-9) / (top + 1e-9).sum()
        V = np.full(n + 1, D * (1 + self.r_kg / self.d_kg))
        V[self.at + 1:] = max(V[0] - self.vapor, D)
        return t_top + (t_bottom - t_top) * np.arange(n + 1) / n, x, x.copy(), V, D

    def run(self, part):
        """`part` is how far the vapor gets towards equilibrium on each tray."""
        mix, n, f, F = self.mix, self.trays, self.at, self.feed
        e = np.append(np.full(n, part), 1.0)
        t, x, y, V, D = self.guess() if self.T is None else (self.T, self.x, self.y, self.V, self.D)
        cooled = self.cool(y[0] if self.T is not None else self.first_overhead)
        reflux, wet = self.r_kg / (cooled[2] @ mix.kg_mol), cooled[2] / (y[0] if self.T is not None else self.first_overhead)
        for turn in range(3000):
            L = np.append(V[1:], 0.0) + np.where(np.arange(n + 1) >= f, F, 0.0) - D
            k = mix.ratio(t, self.p, x, y)
            x_new, y_new = self.substances(k, V, L, reflux, wet, e)
            x_new, y_new = x_new / x_new.sum(1)[:, None], y_new / y_new.sum(1)[:, None]
            miss = np.log((mix.ratio(t, self.p, x_new, y_new) * x_new).sum(1))
            t_new = t - np.clip(miss / 0.03, -8, 8)
            self.cooled = cooled = self.cool(y_new[0])
            up, reflux, wet = (self.d_kg + self.r_kg) / (y_new[0] @ mix.kg_mol), self.r_kg / (cooled[2] @ mix.kg_mol), cooled[2] / y_new[0]
            D = up - reflux
            hv, hl = mix.phase(t_new, self.p, y_new, False)[1], mix.phase(t_new, self.p, x_new, True)[1]
            hr = mix.phase([cooled[0]], [self.p0], cooled[2][None], True)[1][0]
            V_new = np.empty(n + 1)
            V_new[0] = up
            for j in range(n):
                fed = (F, self.feed_j_s) if j >= f else (0.0, 0.0)
                V_new[j + 1] = (V_new[0] * (hv[0] - hl[j]) - reflux * (hr - hl[j]) - (fed[1] - fed[0] * hl[j])) / (hv[j + 1] - hl[j])
            change = max(np.abs(t_new - t).max(), np.abs(x_new - x).max(), np.abs(V_new / V - 1).max())
            # On its way a flow may not leave a stage without liquid. A column that ends there does not settle.
            least = np.where(np.arange(n + 1) <= f, 1.1 * D, 0.1 * D)
            x, y, t, V = x_new, y_new, t_new, np.maximum(V + np.clip(0.7 * (V_new - V), -0.3 * V, 0.5 * V), least)
            if change < 1e-11:
                break
        else:
            raise ArithmeticError("the column did not settle")
        B = F - D
        self.T, self.x, self.y, self.V, self.L = t, x, y, V, L
        self.d, self.b, self.D, self.B = (up * y[0] - reflux * cooled[2]) / D, x[-1], D, B
        left = cooled[1] and mix.phase([cooled[0]], [self.p0], cooled[3][None], False)[1][0]
        self.condenser = up * (hv[0] - (1 - cooled[1]) * hr - cooled[1] * left)
        self.reboiler = up * hv[0] - reflux * hr + B * hl[-1] - self.feed_j_s
        return self

    def substances(self, k, V, L, reflux, wet, e):
        """Each substance's balance over all stages, solved from the top down and back up. What rises from a tray is part * k * x plus what came to it.
        `wet` is each substance's share in the reflux over its share in the overhead."""
        n, f = self.trays, self.at
        p, q, above = np.zeros(len(self.z)), wet, reflux  # liquid from above = p + q * (vapor of this stage)
        ps, qs, steps = [], [], []
        for j in range(n + 1):
            below = V[j + 1] if j < n else 0.0
            a, h, fed = 1.0, 0.0, 0.0
            if j == f:
                a, h = below / (below + self.vapor), self.vapor * self.y_feed / (below + self.vapor)
                fed = self.feed * self.z
            ek, g, h = e[j] * k[j], (1 - e[j]) * a, (1 - e[j]) * h
            out = V[j] - above * q
            under = L[j] + out * ek
            p, q = (above * p + fed - out * h) / under, (below - out * g) / under  # x = p + q * y below
            steps.append((ek, g, h))
            ps.append(p)
            qs.append(q)
            above = L[j]
        x, y = np.empty_like(k), np.empty_like(k)
        lower = np.zeros(len(self.z))
        for j in range(n, -1, -1):
            x[j] = ps[j] + qs[j] * lower
            ek, g, h = steps[j]
            y[j] = ek * x[j] + g * lower + h
            lower = y[j]
        return x, y


def keys(mix, column, kelvin, pascal):
    """The neighbours in volatility between which the column parts the feed, and the ratio of their equilibrium constants in the feed's composition."""
    z = column.z
    k = mix.ratio([kelvin], [pascal], z[None], z[None])[0]
    up = column.D * column.d / (column.feed * z) > 0.5
    light = min((i for i in range(len(z)) if up[i]), key=lambda i: k[i])
    heavy = max((i for i in range(len(z)) if not up[i]), key=lambda i: k[i])
    return light, heavy, k[light] / k[heavy]


def oconnell(viscosity_pa_s, volatility):
    return 0.503 * (1000 * viscosity_pa_s * volatility) ** -0.226


def settle(column):
    """Runs the column until O'Connell's number fits the column that it gives."""
    mix, part = column.mix, 0.7
    for _ in range(50):
        column.run(part)
        kelvin = (column.T[0] + column.T[-1]) / 2
        light, heavy, volatility = keys(mix, column, kelvin, (column.p[0] + column.p[-1]) / 2)
        new = oconnell(mix.viscosity(kelvin, column.z), volatility)
        if abs(new - part) < 1e-12:
            column.part, column.keys, column.volatility = part, (mix.names[light], mix.names[heavy]), volatility
            column.cp = 1000 * mix.viscosity(kelvin, column.z)
            return column
        part = new
    raise ArithmeticError("the efficiency did not settle")


def rival(column, overhead):
    """What a rule for the overhead gives: both compositions, and an even rise of temperature from the distillate's dew point to the bottoms' bubble point."""
    mix = column.mix
    bottoms = column.feed * column.z - overhead
    top = mix.boil(column.p[0], overhead + 1e-12, dew=True)[0]
    bottom = mix.boil(column.p[-1], bottoms + 1e-12)[0]
    return overhead, bottoms, top + (bottom - top) * np.arange(column.trays + 1) / column.trays


def sharp_cut(column):
    """The substances go overhead in the order of their boiling points until the distillate is full."""
    mix, left = column.mix, column.d_kg
    boiling = [mix.boil(101325.0, np.eye(len(column.z))[i] + 0.0)[0] for i in range(len(column.z))]
    overhead = np.zeros(len(column.z))
    for i in np.argsort(boiling):
        overhead[i] = min(column.feed * column.z[i], left / mix.kg_mol[i])
        left -= overhead[i] * mix.kg_mol[i]
    return rival(column, overhead)


def fenske(column):
    """Endless reflux on as many equilibrium stages as the trays times O'Connell's number, plus the reboiler."""
    mix, z = column.mix, column.feed * column.z
    stages, kelvin, pascal = column.part * column.trays + 1, 370.0, (column.p[0] + column.p[-1]) / 2
    for _ in range(200):
        k = mix.ratio([kelvin], [pascal], column.z[None], column.z[None])[0]
        ln = stages * np.log(k / k.max())
        lo, hi = -200.0, 200.0
        for _ in range(200):
            c = (lo + hi) / 2
            overhead = z / (1 + np.exp(-c - ln))
            lo, hi = (c, hi) if overhead @ mix.kg_mol < column.d_kg else (lo, c)
        result = rival(column, overhead)
        new = (result[2][0] + result[2][-1]) / 2
        if abs(new - kelvin) < 1e-10:
            return result
        kelvin = new
    raise ArithmeticError("Fenske did not settle")


class Porvoo:
    """The dehexanizer. Its products are compared in w%, and its feed was first read as if its temperature had been measured on its tray."""

    name, posted, half = "dehexanizer/porvoo", "light_column_forecast.tsv", "distillate"
    thermometers = ("overhead_temperature", "tray_34_temperature", "tray_31_temperature", "tray_4_temperature", "bottoms_temperature")
    allowed = {"temperatures": 2.0, "distillate": 3.0}

    def __init__(self):
        self.x = printed(self.name)
        self.names = [n for n in SUBSTANCES if f"feed_{n}" in self.x]

    def column(self, before_pa=None, mix=None, trays=None):
        x, mix = self.x, mix or Mixture(self.names)
        return Column(mix, trays or int(x["trays"]), int(x["feed_tray"]), 1000 * x["top_pressure"], 1000 * x["bottom_pressure"], x["feed"] / 3600,
                      x["feed_temperature"] + ZERO, np.array([x[f"feed_{n}"] for n in self.names]), x["distillate"] / 3600, x["reflux"] / 3600,
                      x["reflux_temperature"] + ZERO, before_pa)

    def answers(self, column, overhead, bottoms, kelvin):
        """The posted quantities: five temperatures in °C, both compositions in w%, the bottoms in kg/h."""
        mix, n = column.mix, column.trays
        rows = dict(zip(self.thermometers, (0, n - 34, n - 31, n - 4, n)))
        out = {name: (kelvin[i] - ZERO, "degC") for name, i in rows.items()}
        out["bottoms"] = 3600 * float(bottoms @ mix.kg_mol), "kg/h"
        for product, moles in (("distillate", overhead), ("bottoms", bottoms)):
            w = moles * mix.kg_mol
            out |= {f"{product}_{name}": (v, "w%") for name, v in zip(mix.names, 100 * w / w.sum())}
        return out


class Debutanizer:
    """The test run. Its trays count from 30 down to 2, and tray 1 only collects the liquid for the reboiler. Products are compared in mol%."""

    name, posted, half = "debutanizer/test-run-2001", "light_column_second_forecast.tsv", "top_product"
    thermometers = ("overhead_temperature", "lowest_tray_temperature", "reboiler_return_temperature")
    allowed = {"temperatures": 2.0, "feed_after_valve_temperature": 2.0, "top_product": 1.0, "bottoms": 1.0}

    def __init__(self):
        self.x = printed(self.name)
        # The rule compares the lowest tray, which is tray 2. The thermometer stands on tray 3, as was seen only after the score.
        self.x["lowest_tray_temperature"] = self.x["tray_3_temperature"]
        self.names = [n for n in SUBSTANCES if f"feed_{n}" in self.x]

    def column(self, feed="feed_sum_of_products", mix=None):
        x, mix = self.x, mix or Mixture(self.names)
        day = lambda q: x[q] / 86.4
        pa = lambda q: x[q] * 1e5 + ATMOSPHERE
        return Column(mix, int(x["highest_tray"] - x["lowest_contacting_tray"]) + 1, int(x["tray_below_feed"] - x["lowest_contacting_tray"]) + 1,
                      pa("overhead_pressure"), pa("bottoms_pressure"), day(feed), x["feed_temperature"] + ZERO,
                      np.array([x[f"feed_{n}"] for n in self.names]) * mix.kg_mol, day("top_product"), day("reflux"), x["reflux_temperature"] + ZERO,
                      pa("feed_pressure"))

    def answers(self, column, overhead, bottoms, kelvin):
        """The posted quantities: temperatures in °C, both compositions in mol%, the bottoms in t/d."""
        mix, n = column.mix, column.trays
        out = {name: (kelvin[i] - ZERO, "degC") for name, i in zip(self.thermometers, (0, n - 1, n))}
        out["bottoms"] = 86.4 * float(bottoms @ mix.kg_mol), "t/d"
        if kelvin is column.T:
            joules = column.feed_j_s / column.feed
            pascal = self.x["feed_pressure_after_valve"] * 1e5 + ATMOSPHERE
            out["feed_after_valve_temperature"] = column.throttle(joules, pascal, self.x["feed_temperature"] + ZERO)[0] - ZERO, "degC"
        for product, moles in (("top_product", overhead), ("bottoms", bottoms)):
            out |= {f"{product}_{name}": (v, "mol%") for name, v in zip(mix.names, 100 * moles / moles.sum())}
        return out


GASES = {"h2": "hydrogen", "c1": "methane", "c2": "ethane", "c3": "propane", "propylene": "propane", "ic4": "isobutane", "butylene": "isobutane", "nc4": "n-butane",
         "ic5": "isopentane", "nc5": "n-pentane"}
AROMATICS = {"a6": "benzene", "a7": "toluene", "a8_1": "ethylbenzene", "a8_2": "p-xylene", "a8_3": "m-xylene", "a8_4": "o-xylene", "a9": "1,2,4-trimethylbenzene",
             "a10": "1,2,4,5-tetramethylbenzene"}
PARAFFINS = {5: ("n-pentane", "isopentane"), 6: ("n-hexane", "2-methylpentane"), 7: ("n-heptane", "2-methylhexane"), 8: ("n-octane", "2-methylheptane"), 9: ("n-nonane", "n-nonane")}


class BehindReformer:
    """The two product columns behind the reformer that Pashikanti (2011) followed for six months. The first takes the gases, LPG and pentanes off, the
    second parts its bottoms at toluene. Stages count from the top, and each is in equilibrium. Vapor and LPG are compared in mol%, the rest in w%."""

    posted = "light_column_reformer_forecast.tsv"

    def __init__(self, number, printed_rows=False, warmer=0.0, others=()):
        """`printed_rows` takes the reformate's paraffins as the table prints them. `warmer` heats the feed, and `others` replaces substances."""
        self.name, self.warmer = f"reformer/pashikanti-da{number}", warmer
        self.first, self.prefix = number == 301, f"da{number}_"
        self.x, plant = printed(self.name), printed("reformer/pashikanti")
        others, mol = dict(others), {n: np.zeros(3) for n in SUBSTANCES}
        kg = lambda n: SUBSTANCES[n][1] * CARBON + SUBSTANCES[n][2] * HYDROGEN
        streams = []
        for stream in ("vapor", "lpg"):
            parts = {key: plant.get(f"{stream}_{key}", 0.0) for key in GASES}
            mass = sum(v * kg(GASES[key]) for key, v in parts.items())
            streams.append([(GASES[key], v * kg(GASES[key]) / mass) for key, v in parts.items()])
        ring = plant["reformate_n5"]
        liquid = [("cyclopentane", ring), ("methylcyclohexane", plant["reformate_naphthenes"] - ring)]
        liquid += [(others.get(n, n), plant[f"reformate_{key}"]) for key, n in AROMATICS.items()]
        # The table has them in the rows of C6 to C9.
        liquid += [(n, plant[f"reformate_paraffin_row_printed_C{row}"] / 2) for row in range(6, 10) for n in PARAFFINS[row - (not printed_rows)]]
        mass = sum(v for _, v in liquid)
        streams.append([(n, v / mass) for n, v in liquid])
        for i, (stream, rate) in enumerate(zip(streams, ("vapor_rate", "lpg_rate", "reformate_rate"))):
            for n, w in stream:
                mol[n][i] += w * plant[rate] / 3.6 / kg(n)
        wanted = [n for n in SUBSTANCES if (mol[n].sum() if self.first else mol[n][2]) > 0]
        self.names, self.streams = wanted, np.array([mol[n] for n in wanted]).T
        self.leaves = plant["vapor_rate"] / 3.6
        self.overhead = (plant["vapor_rate"] + plant["lpg_rate"]) / 3.6
        self.reformate = plant["reformate_rate"] / 3.6

    def column(self, mix=None):
        x, mix, trays = self.x, mix or Mixture(self.names), int(self.x["stages"])
        top, bottom = 1000 * (x["condenser_pressure"] + x["condenser_pressure_loss"]), 1000 * x["reboiler_pressure"]
        stage = int(x["feed_stage"])
        feed = self.streams.sum(0) if self.first else self.streams[2]
        # Hydrogen, methane and ethane stay out of the boiling point: with them the feed has none.
        dense = [i for i, n in enumerate(self.names) if n not in ("hydrogen", "methane", "ethane")]
        rest = type(mix)([self.names[i] for i in dense])
        kelvin = rest.boil(top + (bottom - top) * (stage - 1) / (trays - 1), feed[dense], 430.0)[0] + self.warmer
        if self.first:
            over, leaves = self.overhead, self.leaves
            lpg = self.streams[1]
            reflux = x["reflux_ratio"] * self.streams[:2].sum() * (lpg @ mix.kg_mol) / lpg.sum()
        else:
            months = [printed(f"reformer/pashikanti-month-{m}")["splitter_overhead"] for m in range(1, 7)]
            over, leaves = sum(months) / 600 * self.reformate, 0.0
            reflux = x["reflux_ratio"] * over
        return Column(mix, trays, trays - stage + 1, top, bottom, feed @ mix.kg_mol, kelvin, feed * mix.kg_mol, over, reflux, None, None, leaves, 1000 * x["condenser_pressure"])

    def line(self, column):
        """The rival: an even rise from the dew point of the overhead to the boiling point of the bottoms. The first column's products are as measured, the
        second's are cut sharply, because nobody analyzed them."""
        if self.first:
            overhead, bottoms = self.streams[:2].sum(0), self.streams[2]
            kelvin = rival(column, overhead)[2]
        else:
            overhead, bottoms, kelvin = sharp_cut(column)
        z = overhead / overhead.sum()
        if self.first:
            low, high = COLDEST, column.mix.boil(column.p0, z, dew=True)[0]
            for _ in range(60):
                middle = (low + high) / 2
                share, _, y = column.mix.flash(middle, column.p0, z)
                low, high = (low, middle) if share * (y @ column.mix.kg_mol) > self.leaves / overhead.sum() else (middle, high)
            cold = high
        else:
            cold = column.mix.boil(column.p0, z)[0]
        return np.append(cold, kelvin)

    def answers(self, column):
        """The posted quantities: temperatures in °C from the condenser to the reboiler, products in mol% and w%, duties in MW."""
        mix, at = column.mix, self.prefix
        rows = ["condenser", *(f"stage_{j + 1}" for j in range(column.trays)), "reboiler"]
        kelvin, _, x0, y0 = column.cooled
        out = {f"{at}{name}": (t - ZERO, "degC") for name, t in zip(rows, np.append(kelvin, column.T))}
        products = [("bottoms", column.b, True)]
        products[:0] = [("vapor", y0, False), ("lpg", x0, False)] if self.first else [("overhead", x0, True)]
        for product, moles, by_mass in products:
            parts = moles * mix.kg_mol if by_mass else moles
            out |= {f"{at}{product}_{n}": (v, "w%" if by_mass else "mol%") for n, v in zip(mix.names, 100 * parts / parts.sum())}
        out[f"{at}condenser_duty"], out[f"{at}reboiler_duty"] = (column.condenser / 1e6, "MW"), (column.reboiler / 1e6, "MW")
        return out

    def misses(self, celsius):
        """How far temperatures from the condenser to the reboiler are from the plant's marks. Between two stages they rise evenly, as the rule has it."""
        marks = [(self.x[f"mark_{i}_stage"], self.x[f"mark_{i}_temperature"]) for i in range(1, 5) if f"mark_{i}_stage" in self.x]
        return np.array([np.interp(stage, range(len(celsius)), celsius) - there for stage, there in marks])

    def ways(self, column):
        column.run(1.0)
        found = self.answers(column)
        line = {q: (t - ZERO, "degC") for q, t in zip(found, self.line(column))}
        return {"column": found, "line": line}


def printed(case):
    return {r["quantity"]: float(r["printed"].replace(",", "")) for r in table("figures.tsv") if r["case"] == case}


def ways(plant, column):
    """What the column, the sharp cut and Fenske's law say, in the posted quantities."""
    if isinstance(plant, BehindReformer):
        return plant.ways(column)
    column = settle(column)
    each = {"column": (column.D * column.d, column.B * column.b, column.T), "sharp_cut": sharp_cut(column), "fenske": fenske(column)}
    return {name: plant.answers(column, *way) for name, way in each.items()}


def score(plant, found):
    """Misses by the rule of the bead: RMS of the temperatures, and what stands with the wrong substance in 100 parts of a product."""
    x = plant.x
    misses = [found[q][0] - x[q] for q in plant.thermometers]
    out = {"temperatures": math.sqrt(sum(m * m for m in misses) / len(misses))}
    if "feed_after_valve_temperature" in found:
        out["feed_after_valve_temperature"] = abs(found["feed_after_valve_temperature"][0] - x["feed_after_valve_temperature"])
    for product in (plant.half, "bottoms"):
        out[product] = sum(abs(found[f"{product}_{n}"][0] - x.get(f"{product}_{n}", 0.0)) for n in plant.names) / 2
    return out, misses


def misplaced(plant, found):
    """What stands in the wrong product, in the unit of the flows: by the plant's own products a substance belongs where most of it goes."""
    x, sums = plant.x, []
    for values in ({q: v[0] for q, v in found.items()}, x):
        below, above = [], []
        for n in plant.names:
            up, down = (x[plant.half] * x.get(f"{plant.half}_{n}", 0.0), x["bottoms"] * x.get(f"bottoms_{n}", 0.0))
            (below if up > down else above).append(x["bottoms"] * values.get(f"bottoms_{n}", 0.0) / 100 if up > down else x[plant.half] * values.get(f"{plant.half}_{n}", 0.0) / 100)
        sums.append((sum(below), sum(above)))
    return sums


class IdealSolution(Mixture):
    """Raoult's law with the vapor pressures that the equation gives to each substance alone. Heats stay as they are."""

    def __init__(self, names):
        super().__init__(names)
        self.curves = []
        for name in names:
            one = Mixture([name])
            pascal = np.geomspace(2e4, 0.8 * one.pc[0], 60)
            kelvin = 0.6 * one.tc[0]
            points = []
            for p in pascal:
                kelvin = one.boil(p, np.array([1.0]), kelvin)[0]
                points.append((1 / kelvin, math.log(p)))
            self.curves.append(np.array(points[::-1]))

    def ratio(self, t, p, x, y):
        t, p = np.atleast_1d(np.asarray(t, float)), np.atleast_1d(np.asarray(p, float))
        columns = []
        for curve in self.curves:
            inverse, log = curve.T
            value = np.interp(1 / t, inverse, log)
            for end, inside in ((0, 1), (-1, -2)):  # a straight line beyond both ends
                beyond = 1 / t < inverse[0] if end == 0 else 1 / t > inverse[-1]
                slope = (log[inside] - log[end]) / (inverse[inside] - inverse[end])
                value = np.where(beyond, log[end] + slope * (1 / t - inverse[end]), value)
            columns.append(np.exp(value) / p)
        return np.array(columns).T


def after():
    """Nothing of this was foretold."""
    porvoo, butane = Porvoo(), Debutanizer()

    def show(plant, label, column, settled=False):
        column = column if settled else settle(column)
        found = plant.answers(column, column.D * column.d, column.B * column.b, column.T)
        s, misses = score(plant, found)
        (low, high), measured = misplaced(plant, found)
        print(f"{plant.name.split('/')[0]:12} {label:44} " + " ".join(f"{v:7.4f}" for v in s.values()) + f"  reboiler {column.reboiler / 1e6:7.4f} condenser {column.condenser / 1e6:7.4f} MW"
              f"  feed's vapor {100 * column.share:6.3f} %  lights below {low:7.1f} ({measured[0]:.1f}), heavies above {high:7.1f} ({measured[1]:.1f})")
        return column

    print("dehexanizer: temperatures K, distillate and bottoms in 100 kg, flows in kg/h; debutanizer: temperatures K, feed after valve K, top and bottoms in 100 mol, flows in t/d")
    for before, label in ((None, "feed measured on its tray, as posted"), (4e5, "feed measured at 400 kPa"), (1e6, "feed measured at 1 MPa")):
        column = show(porvoo, label, porvoo.column(before))
        for part, who in ((0.75, "authors' 0.75"), (1.0, "trays in equilibrium")):
            show(porvoo, f"  {who}", column.run(part), True)
        best = min((round(0.5 + 0.05 * i, 2) for i in range(11)), key=lambda part: rms(porvoo, column.run(part)))
        show(porvoo, f"  best of 0.5 to 1.0: {best}", column.run(best), True)
    show(porvoo, "ideal solution, 400 kPa", porvoo.column(4e5, IdealSolution(porvoo.names)))
    show(porvoo, "critical data of the PSRK table, 400 kPa", porvoo.column(4e5, Mixture(porvoo.names, psrk=True)))
    column = show(butane, "as posted", butane.column())
    tray3 = column.T[column.trays - 2] - ZERO
    print(f"debutanizer  the thermometer stands on tray 3, one above the lowest: {tray3:.3f} °C there, RMS {beside(butane, column):.4f} K")
    for part in (0.6, 0.63, 0.64, 0.65, 0.74, 0.8, 1.0):
        column.run(part)
        show(butane, f"  efficiency {part}", column, True)
        print(f"debutanizer    with tray 3: RMS {beside(butane, column):.4f} K")
    show(butane, "measured feed instead of the products' sum", butane.column("feed_measured"))
    show(butane, "ideal solution", butane.column(mix=IdealSolution(butane.names)))
    show(butane, "critical data of the PSRK table", butane.column(mix=Mixture(butane.names, psrk=True)))
    after_reformer()
    authors = printed("debutanizer/authors-simulation")
    authors["lowest_tray_temperature"] = authors["tray_3_temperature"]
    s, _ = score(butane, {q: (v, "") for q, v in authors.items()} | {f"{p}_{n}": (authors.get(f"{p}_{n}", 0.0), "") for p in ("top_product", "bottoms") for n in butane.names})
    print("debutanizer  the authors' own simulation " + " ".join(f"{v:.4f}" for v in s.values()))


def after_reformer():
    """What moves the two columns behind the reformer, and what the plant's marks say of its printed products."""
    def show(number, label, less=1.0, law=None, **options):
        plant = BehindReformer(number, **options)
        column = plant.column(law and law(plant.names))
        column.r_kg *= less
        column.run(1.0)
        celsius = np.append(column.cooled[0], column.T) - ZERO
        misses = plant.misses(celsius)
        print(f"da{number} {label:32} RMS {math.sqrt(np.mean(misses ** 2)):7.3f} K  misses " + " ".join(f"{m:+7.2f}" for m in misses)
              + f"  stage 1 {celsius[1]:7.2f} C  condenser {column.condenser / 1e6:6.2f} reboiler {column.reboiler / 1e6:6.2f} MW  feed's vapor {100 * column.share:5.2f} mol%")

    for number in (301, 302):
        show(number, "as posted")
        for warmer in (-20.0, 10.0, 20.0):
            show(number, f"feed {warmer:+.0f} K", warmer=warmer)
        show(number, "paraffins in the printed rows", printed_rows=True)
    # Hydrogen has no vapor pressure, so there is no ideal solution for the first column.
    show(302, "ideal solution", law=IdealSolution)
    for number, less in ((301, 0.5), (301, 0.7), (302, 0.7), (302, 0.8)):
        show(number, f"{less} of the reflux", less)
    plant = BehindReformer(301)
    column, overhead = plant.column(), plant.streams[:2].sum(0)
    for celsius in (25.83, plant.x["mark_1_temperature"]):
        share, _, y = column.mix.flash(celsius + ZERO, column.p0, overhead / overhead.sum())
        print(f"da301 the printed overhead at {celsius} C: {3.6 * share * overhead.sum() * (y @ column.mix.kg_mol):.2f} t/h of vapor, {3.6 * plant.leaves:.1f} printed")
    for product, moles in zip(("vapor", "lpg"), plant.streams):
        print(f"da301 {product:5} as printed, mol%: " + ", ".join(f"{n} {100 * v / moles.sum():.2f}" for n, v in zip(plant.names, moles) if v > 0))


def rms(plant, column):
    return score(plant, plant.answers(column, column.D * column.d, column.B * column.b, column.T))[0]["temperatures"]


def beside(plant, column):
    """RMS of the debutanizer's temperatures with the lower thermometer where the paper has it."""
    kelvin = [column.T[i] - ZERO - plant.x[q] for q, i in zip(plant.thermometers, (0, column.trays - 2, column.trays))]
    return math.sqrt(sum(v * v for v in kelvin) / 3)


def boiling(row, bar):
    """Where the equation lets a substance boil. Nothing close to its critical point or below FORL's range."""
    one = Mixture([row["substance"]])
    if bar * 1e5 > 0.9 * one.pc[0] or one.tc[0] < COLDEST:
        return None
    kelvin = one.boil(bar * 1e5, np.array([1.0]), one.tc[0] * (0.75 if bar < 20 else 0.9))[0]
    return kelvin if COLDEST < kelvin < HOTTEST else None


def pure():
    """The equation against measured curves: boiling points at five pressures as misses in K and in percent of the pressure, heats of vaporization."""
    print(f"{'substance':32}{'curve':9}" + "".join(f"{b:>4} bar  K    %  " for b in BAR) + " heat of vaporization at 1 atm, %")
    worst, worst_heat = [0.0] * len(BAR), 0.0
    for name, row in substances().items():
        line = f"{name:32}{row['curve']:9}"
        for i, bar in enumerate(BAR):
            kelvin, measured = boiling(row, bar), row[f"curve_{bar}_bar_k"]
            if kelvin is None or measured == "-":
                line += f"{'-':>10}{'-':>7}"
                continue
            miss, slope = kelvin - float(measured), (boiling_pressure(row, float(measured)) / (bar * 1e5) - 1) * 100
            worst[i] = max(worst[i], abs(slope))
            line += f"{miss:+10.3f}{slope:+7.2f}"
        if row["measured_latent_j_mol"] != "-" and boiling(row, 1):
            one = Mixture([name])
            kelvin = one.boil(ATMOSPHERE, np.array([1.0]), 0.7 * one.tc[0])[0]
            heat = latent(one, kelvin, ATMOSPHERE)
            off = 100 * (heat / float(row["measured_latent_j_mol"]) - 1)
            worst_heat = max(worst_heat, abs(off))
            line += f"{off:+10.2f}"
        print(line)
    print("largest misses of the pressure, %: " + ", ".join(f"{v:.2f}" for v in worst) + f"; of the heat of vaporization, %: {worst_heat:.2f}")


def boiling_pressure(row, kelvin):
    """The equation's vapor pressure."""
    one, x = Mixture([row["substance"]]), np.array([[1.0]])
    pascal = one.pc[0] * 10 ** (-7 / 3 * (1 + one.w[0]) * (one.tc[0] / kelvin - 1))
    for _ in range(300):
        k = one.ratio([kelvin], [pascal], x, x)[0, 0]
        pascal *= k
        if abs(k - 1) < 1e-13:
            return pascal
    raise ArithmeticError("no vapor pressure")


def latent(one, kelvin, pascal):
    below, above = (one.phase([kelvin], [pascal], np.array([[1.0]]), side)[1][0] for side in (True, False))
    return above - below


def records(package):
    """hydrocarbons.tsv: each substance's constants as the package prints them, where measured curves say it boils, and what this script makes of it."""
    with tarfile.open(package) as archive:
        def read(name):
            rows = list(csv.reader(io.StringIO(archive.extractfile(f"chemicals-1.5.2/chemicals/{name}.tsv").read().decode("utf-8")), delimiter="\t"))
            return {r[0].strip(): dict(zip(rows[0], r)) for r in rows[1:]}

        yaws, psrk = read("Critical Properties/Yaws Collection"), read("Critical Properties/Appendix to PSRK Revision 4")
        trc = read("Heat Capacity/TRC Thermodynamics of Organic Compounds in the Gas State")
        vdi = read("Viscosity/VDI PPDS Dynamic viscosity of saturated liquids polynomials")
        wagner, antoine = read("Vapor Pressure/Wagner Original McGarry"), read("Vapor Pressure/Landolt_antoine_V20")
        heats = read("Phase Change/CRC Handbook Heat of Vaporization")
    rows = substances()
    rows.clear()
    for name, (cas, carbon, hydrogen, *other) in SUBSTANCES.items():
        donor = other[0] if other else name
        critical, group = yaws[cas], psrk.get(cas, {})
        row = {"substance": name, "cas": cas, "carbon": carbon, "hydrogen": hydrogen, "critical_k": critical["Tc"], "critical_pa": critical["Pc"], "acentric": critical["omega"]}
        row |= {f"a{i}": trc[cas][f"a{i}"] for i in range(8)} | {"viscosity_of": donor} | {k: vdi.get(SUBSTANCES[donor][0], {}).get(k, "-") for k in "ABCDE"}
        row |= {column: group.get(k, "-") or "-" for column, k in (("psrk_k", "Tc"), ("psrk_pa", "Pc"), ("psrk_acentric", "omega"))}
        row["measured_latent_j_mol"] = heats.get(cas, {}).get("HvapTb", "-") or "-"
        curve = None if cas in MISLABELLED else wagner.get(cas)
        row["curve"] = "wagner" if curve else "antoine"
        for bar in BAR:
            kelvin = measured_boiling({k: float(v) for k, v in (curve or antoine[cas]).items() if k in ("A", "B", "C", "D", "Pc", "Tc", "Tmin", "Tmax")}, bar * 1e5)
            row[f"curve_{bar}_bar_k"] = "-" if kelvin is None else f"{kelvin:.4f}"
        rows[name] = row
    for name, row in rows.items():
        for bar in BAR:
            kelvin = boiling(row, bar)
            row[f"boils_{bar}_bar_k"] = "-" if kelvin is None else f"{kelvin:.8f}"
        one, boils = Mixture([name]), row["boils_1_bar_k"]
        row["vapor_1_bar_j_mol"] = "-" if boils == "-" else f"{one.phase([float(boils)], [1e5], np.array([[1.0]]), False)[1][0]:.5f}"
        row["latent_1_bar_j_mol"] = "-" if boils == "-" else f"{latent(one, float(boils), 1e5):.5f}"
        row["vapor_600_k_j_mol"] = f"{one.phase([600.0], [1e5], np.array([[1.0]]), False)[1][0]:.5f}"
        # The atlas says nothing of a liquid above its critical temperature.
        row["viscosity_340_k_cp"] = f"{1000 * one.viscosity(340.0, np.array([1.0])):.10f}" if one.tc[0] > 340 else "-"
    print("\t".join(next(iter(rows.values()))))
    for row in rows.values():
        print("\t".join(str(v) for v in row.values()))


def measured_boiling(c, pascal):
    """Where a measured curve reaches a pressure, K. McGarry's Wagner equation, or Antoine's inside its own range."""
    if "D" not in c:
        kelvin = c["B"] / (c["A"] - math.log(pascal)) - c["C"]
        return kelvin if c["Tmin"] <= kelvin <= c["Tmax"] else None
    low, high = 0.4 * c["Tc"], c["Tc"]
    for _ in range(80):
        kelvin = (low + high) / 2
        s = 1 - kelvin / c["Tc"]
        there = c["Pc"] * math.exp((c["A"] * s + c["B"] * s ** 1.5 + c["C"] * s ** 3 + c["D"] * s ** 6) * c["Tc"] / kelvin)
        low, high = (kelvin, high) if there < pascal else (low, kelvin)
    return kelvin


def main():
    if "--records" in sys.argv:
        return records(sys.argv[sys.argv.index("--records") + 1])
    if "--pure" in sys.argv:
        return pure()
    if "--after" in sys.argv:
        return after()
    differ = 0
    for plant in (Porvoo(), Debutanizer(), BehindReformer(301), BehindReformer(302)):
        found = ways(plant, plant.column())
        if "--check" in sys.argv:
            rows, apart = [r for r in table(plant.posted) if r["quantity"].startswith(getattr(plant, "prefix", ""))], 0.0
            assert [r["quantity"] for r in rows] == list(found["column"]) or {r["quantity"] for r in rows} == set(found["column"]), plant.name
            for row in rows:
                for way, values in found.items():
                    if (row[way] == "-") != (row["quantity"] not in values):
                        raise ValueError(f"{plant.name} {row['quantity']} {way}")
                    if row[way] != "-":
                        apart = max(apart, abs(values[row["quantity"]][0] - float(row[way])))
            # The posted files have six decimals.
            differ += apart > 1.5e-6
            print(f"{plant.name}: {len(rows)} posted quantities, largest difference {apart:.1e}")
        elif "--score" in sys.argv and isinstance(plant, BehindReformer):
            rows = [q for q in found["line"]]
            for way, values in found.items():
                misses = plant.misses([values[q][0] for q in rows])
                print(f"{plant.name} {way:10}temperatures {math.sqrt(np.mean(misses ** 2)):.4f} of 2.0  misses " + " ".join(f"{v:+.2f}" for v in misses))
        elif "--score" in sys.argv:
            for way, values in found.items():
                s, misses = score(plant, values)
                print(f"{plant.name} {way:10}" + "  ".join(f"{q} {v:.4f}" + (f" of {plant.allowed[q]}" if q in plant.allowed else "") for q, v in s.items()) + "  misses " + " ".join(f"{v:+.2f}" for v in misses))
        else:
            print(f"{plant.name}\tunit\t" + "\t".join(found))
            for quantity, (_, unit) in found["column"].items():
                print(f"{quantity}\t{unit}\t" + "\t".join(f"{v[quantity][0]:.6f}" if quantity in v else "-" for v in found.values()))
    sys.exit(int(differ > 0))


if __name__ == "__main__":
    main()
