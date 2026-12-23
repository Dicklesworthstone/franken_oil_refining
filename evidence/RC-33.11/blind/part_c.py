"""Part C: MDEA absorber closed with its regenerator."""
import sys
import time
import numpy as np
from common import *
from amine import *

BOUND, KRATE = 0.0272, 2.26e-4
SECT = [0, 0, 1, 1, 2, 2, 2]                # section of each stage, stage 1 (index 0) at the top
TRAYS = np.array([6, 6, 8]) / np.array([2, 2, 3])
TESTS = {  # MMSCFD, H2S %, CO2 %, gas F, psia, gpm, solvent F, wt, shares, residence, rich F, cond F, reb psia, lb/gal
    "a": (22.0, 0.43, 2.99, 59, 432, 72, 74, 0.362, (36, 64, 0), (6.7, 2.9, 2.9), 204, 88, 22, 1.5),
    "b": (14.09, 0.31, 3.08, 60, 393, 70, 79, 0.324, (39, 61, 0), (6.5, 2.9, 2.9), 205, 87, 23, 1.55),
    "c": (14.16, 0.31, 3.02, 60, 393, 70, 77, 0.3225, (11, 24, 65), (20.3, 7.1, 2.9), 204, 93, 23, 1.55)}


class Absorber:
    """Unknowns of a stage: T, ln s, ln c of the liquid; ln(mol/s H2S), ln(mol/s CO2) of the gas leaving."""

    def __init__(self, t, bound=BOUND, rate=KRATE, gasflow="rising"):
        mm, ys, yc, tg, psia, gpm, ts, w, sh, res = TESTS[t][:10]
        self.am = MDEA()
        self.w, self.bound, self.rate, self.gasflow = w, bound, rate, gasflow
        self.G = mm * 1e6 * 0.3048**3 / 86400 * ATM / (R * f2k(60.0))
        self.gs, self.gc = self.G * ys / 100, self.G * yc / 100
        self.inert = self.G - self.gs - self.gc
        self.Tg, self.Ts, self.P = f2k(tg), f2k(ts), psia * PSI
        vol = gpm * GAL / 1000 / 60                       # m3/s
        sh = np.array(sh) / sum(sh)
        self.fv = np.zeros(7)
        self.fv[[0, 2, 4]] = vol * sh
        self.lv = np.cumsum(self.fv)
        self.A = RHO * w / self.am.M / 1000
        self.fa, self.la = self.fv * self.A * 1000, self.lv * self.A * 1000      # mol amine/s
        self.hold = self.lv * np.array([res[k] * TRAYS[k] for k in SECT])        # m3
        self.wpa = (1 - w) / (w / self.am.M)                                     # kg water per mol of amine

    def hl(self, T, s, c):
        q = speciate(self.am, T, np.full_like(T, self.A), s, c, self.bound)
        return q, self.wpa * hliq(T) + amine_sens(self.am, T) - q["heat"]

    def parts(self, x):
        T, s, c, gs, gc = (x[:, 0],) + tuple(np.exp(x[:, i]) for i in range(1, 5))
        q, H = self.hl(T, s, c)
        o = np.ones(1)
        Hf = self.hl(self.Ts * o, self.s0 * o, self.c0 * o)[1][0]
        la = self.la
        up = lambda y: np.append(0, (la * y)[:-1])
        Lin = dict(s=up(s) + self.fa * self.s0, c=up(c) + self.fa * self.c0, H=up(H) + self.fa * Hf)
        Gin = dict(s=np.append(gs[1:], self.gs), c=np.append(gc[1:], self.gc))
        Tin = np.append(T[1:], self.Tg)
        tot = self.inert + gs + gc
        tin = self.inert + Gin["s"] + Gin["c"]
        cpg = 38.0 * (tin if self.gasflow == "rising" else self.G)
        psp, pcp = self.P * gs / tot, self.P * gc / tot
        r = self.rate * q["f"] * self.A * 1000 * self.hold * q["Hc"] * (pcp - q["pc"])
        return T, s, c, gs, gc, q, H, Lin, Gin, Tin, cpg, psp, pcp, r

    def F(self, x):
        T, s, c, gs, gc, q, H, Lin, Gin, Tin, cpg, psp, pcp, r = self.parts(x)
        la = self.la
        out = np.empty_like(x)
        out[:, 0] = np.log((Lin["s"] + Gin["s"]) / (la * s + gs))
        out[:, 1] = np.log((Lin["c"] + Gin["c"]) / (la * c + gc))
        out[:, 2] = np.log(psp / q["ps"])
        out[:, 3] = (Gin["c"] - gc - r) / self.gc
        out[:, 4] = (Lin["H"] + cpg * (Tin - T) - la * H) / (la[-1] * 1e4)
        return out

    def solve(self, s0, c0, x0=None):
        self.s0, self.c0 = s0, c0
        if x0 is None:
            fr = np.linspace(0, 1, 7)
            x0 = np.column_stack([self.Ts + 5 + 15 * fr,
                                  np.log(s0 + (self.gs / self.la[-1]) * 10 ** (-2 * (1 - fr))),
                                  np.log(c0 + 0.6 * self.gc / self.la[-1] * (0.2 + 0.8 * fr)),
                                  np.log(self.gs * 10 ** (-2.0 * (1 - fr))), np.log(self.gc * (0.45 + 0.5 * fr))])
        self.x, nr = newton(self.F, x0, [8.0, 1.0, 1.0, 1.0, 0.5], itmax=60)
        return nr

    def closure(self):
        T, s, c, gs, gc, q, H, Lin, Gin, Tin, cpg, psp, pcp, r = self.parts(self.x)
        la = self.la
        rel = lambda a, b: np.abs(a / b - 1).max()
        duty = la[-1] * R * 5000 * (c[-1] - self.c0)
        st = [rel(Lin["s"] + Gin["s"], la * s + gs), rel(Lin["c"] + Gin["c"], la * c + gc),
              np.abs((Lin["H"] + cpg * (Tin - T) - la * H) / duty).max(), np.abs((Gin["c"] - gc - r) / self.gc).max()]
        o = np.ones(1)
        Hf = self.hl(self.Ts * o, self.s0 * o, self.c0 * o)[1][0]
        ov = [abs((self.gs + la[-1] * self.s0) / (gs[0] + la[-1] * s[-1]) - 1),
              abs((self.gc + la[-1] * self.c0) / (gc[0] + la[-1] * c[-1]) - 1),
              abs((la[-1] * (Hf - H[-1]) + (cpg * (Tin - T)).sum()) / duty)]
        return max(st), max(ov)


class Loop:
    def __init__(self, t, gasflow="rising"):
        self.t = t
        self.ab = Absorber(t, gasflow=gasflow)
        w = self.ab.w
        rf, cf, pr, lbgal = TESTS[t][10:]
        preb = pr * PSI
        Ts = tsat(preb)[0]
        self.steam = lbgal * LB / (GAL / 1000 * RHO)      # kg per kg of solution
        self.rg = Regenerator(MDEA(), w, 0.03, 0.2, f2k(rf), f2k(cf), self.steam * (hvap(Ts) - hliq(Ts)), 10,
                              preb - 25000.0, preb, BOUND, 1.0)
        self.xa = self.xr = None

    def once(self, y):
        s0, c0 = np.exp(y)
        na = self.ab.solve(s0, c0, self.xa)
        if na > 1e-8 and self.xa is not None:
            na = self.ab.solve(s0, c0, None)
        self.xa = self.ab.x
        self.rg.s, self.rg.c = np.exp(self.xa[-1, 1]), np.exp(self.xa[-1, 2])
        nr = self.rg.solve(self.xr)
        self.xr = self.rg.x
        self.nr = (na, nr)
        return self.xr[0, 2:4].copy()

    def solve(self, y, verbose=False):
        """Successive substitution of the two lean loadings (logarithms); it contracts fast."""
        y = np.array(y, float)
        for it in range(40):
            yn = self.once(y)
            g = yn - y
            if verbose:
                print(f"   loop {it}: lean {np.exp(y)}  mismatch {g}  inner {self.nr[0]:.1e} {self.nr[1]:.1e}", flush=True)
            if np.abs(g).max() < 1e-10:
                break
            y = yn
        self.gap = np.abs(g).max()
        return y

    def report(self):
        T, s, c, gs, gc = (self.ab.x[:, 0],) + tuple(np.exp(self.ab.x[:, i]) for i in range(1, 5))
        tot = self.ab.inert + gs[0] + gc[0]
        return dict(H2S_ppm=gs[0] / tot * 1e6, CO2_pct=gc[0] / tot * 100, Tgas=k2f(T[0]), Trich=k2f(T[-1]),
                    lean_s=self.ab.s0, lean_c=self.ab.c0, ds=s[-1] - self.ab.s0, dc=c[-1] - self.ab.c0)


if __name__ == "__main__":
    np.seterr(all="ignore")
    pick = [a for a in sys.argv[1:] if a in TESTS] or list(TESTS)
    gasflow = "constant" if "gasflow" in sys.argv else "rising"
    if "boundload" in sys.argv:
        OPT["bound_in_loading"] = BOUND
    if "molheat" in sys.argv:
        OPT["molecular_heat"] = True
    for t in pick:
        t0 = time.time()
        lp = Loop(t, gasflow)
        lp.solve(np.log([1.5e-3, 1.8e-11]), verbose="-v" in sys.argv)
        q = lp.report()
        print(t, {k: float(f"{v:.5g}") for k, v in q.items()}, "regenerator", {k: float(f"{v:.5g}") for k, v in lp.rg.summary().items()})
        print(f"   closure absorber stage/overall {lp.ab.closure()[0]:.1e} {lp.ab.closure()[1]:.1e}, regenerator "
              f"{lp.rg.closure()[0]:.1e} {lp.rg.closure()[1]:.1e}, loop {lp.gap:.1e}; {time.time() - t0:.0f} s", flush=True)
        if "-p" in sys.argv:
            np.set_printoptions(precision=5, suppress=False, linewidth=150)
            print("   stage T(F), s, c, y_s ppm, y_c %")
            x = lp.ab.x
            tot = lp.ab.inert + np.exp(x[:, 3]) + np.exp(x[:, 4])
            print(np.column_stack([k2f(x[:, 0]), np.exp(x[:, 1]), np.exp(x[:, 2]), np.exp(x[:, 3]) / tot * 1e6, np.exp(x[:, 4]) / tot * 100]))
