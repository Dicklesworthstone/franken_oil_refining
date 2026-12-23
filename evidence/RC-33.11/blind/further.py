"""Two further readings, built on the unchanged programs of parts A and B.
A: the Murphree law in moles of gas per mole of steam, under both closures of the total pressure.
B: the liquid's own equilibrium pressures add up to the stage's pressure.
Also how far each closure strains the phase that it leaves free. Usage: further.py a|b"""
import sys
import numpy as np
from common import *
import part_a
import part_b
from amine import DEA, Regenerator


class RatioTower(part_a.Tower):
    def F(self, x):
        r = super().F(x)                    # balances, heat and pressure closure stay as they are
        T, L, la, ls, V, va, vs = self.unpack(x)
        inn, vin, (pa, ps, pw, HL, HV) = self.flows_in(x)
        E = np.full(self.n, self.E)
        if self.Tc is not None:
            E[-1] = 1.0
        out = V / MW                        # moles of steam leaving and entering
        ent = vin["w"] / MW
        for col, v, vi, p in ((3, va, vin["a"], pa), (4, vs, vin["s"], ps)):
            ro, ri, re = v / out, vi / ent, p / pw
            r[:, col] = (ri + E * (re - ri) - ro) / (ro + ri)
        return r


    def solve(self, via_a=None, verbose=False):
        """Closure (b) with a condenser, or on request, starts from the solution under closure (a)."""
        if via_a is None:
            via_a = self.Tc is not None
        if not (self.bubble and via_a):
            return super().solve(verbose)
        self.bubble = False
        super().solve(verbose)
        self.bubble, self.E = True, self.E0
        self.x, nr = newton(self.F, self.x, [8.0] + [1.0] * 6, itmax=40, verbose=verbose)
        return nr


class BubbleRegenerator(Regenerator):
    def F(self, x):
        r = super().F(x)
        q, HL, HV, pw = self.parts(x)[:4]
        r[:, 5] = np.log(self.P / (pw + q["ps"] + q["pc"]))
        return r


def dea(i, lost, bubble):
    w, s, c, t1, tc, st, bound, E = part_b.RUNS[i]
    cls = BubbleRegenerator if bubble else Regenerator
    r = cls(DEA(), w, s, c, t1 + 273.15, tc + 273.15, st * part_b.latent()[0] * (1 - lost), 12, part_b.PTOP, part_b.PREB, bound, E)
    return r, r.solve()


def strain(P, V, gas, pw, pg):
    """largest (sum of the liquid's equilibrium pressures)/P and largest (water's pressure in the actual vapor)/(its equilibrium)"""
    m = V / MW
    return ((pw + pg) / P).max(), (P * m / (m + gas) / pw).max()


if __name__ == "__main__":
    np.seterr(all="ignore")
    if sys.argv[1] == "a":
        for bubble in (False, True):
            print("A, ratio to steam,", "(b) bubble point" if bubble else "(a) actual vapor")
            for name in part_a.TOWERS:
                t = RatioTower(name, bubble=bubble)
                nr = t.solve()
                q = t.report()
                T, L, la, ls, V, va, vs = t.unpack(t.x)
                pa, ps, pw = t.flows_in(t.x)[2][:3]
                z = strain(t.P, V, va + vs, pw, pa + ps)
                print(f"  {name:4s} {q['nh3']:10.5g} {q['h2s']:10.5g} {q['Tb']:9.3f} {q['Tt']:9.3f} top {q['Vtop']:.5f}  stage {q['stage']:.1e}"
                      f" overall {q['overall']:.1e} resid {nr:.1e}  bubble/P {z[0]:.4f} steam/eq {z[1]:.4f}", flush=True)
    else:
        lost = part_b.lost_share(False)
        for bubble in (False, True):
            print("B, (b) bubble point" if bubble else "B, (a) main reading")
            for i in part_b.RUNS:
                r, nr = dea(i, lost, bubble)
                q, cl = r.summary(), r.closure()
                T, L, s, c, V, vs, vc = r.unpack(r.x)
                e, _, _, pw = r.parts(r.x)[:4]
                z = strain(r.P, V, vs + vc, pw, e["ps"] + e["pc"])
                print(" ", i, {k: float(f"{v:.5g}") for k, v in q.items()}, f"stage {cl[0]:.1e} overall {cl[1]:.1e} resid {nr:.1e}"
                      f"  bubble/P {z[0]:.4f} steam/eq {z[1]:.4f}", flush=True)
