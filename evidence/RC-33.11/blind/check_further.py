"""Scalar second look at the solutions of further.py, with the equilibrium functions of check.py. Usage: check_further.py a|b [towers]"""
import sys
import numpy as np
from check import liquid_a, liquid_am
from common import psat, hliq, hvap, f2k
from further import RatioTower, dea
import part_a
import part_b
np.seterr(all="ignore")


def tower(name, bubble):
    tw = RatioTower(name, bubble=bubble)
    nr = tw.solve()
    T, L, la, ls, V, va, vs = tw.unpack(tw.x)
    gpm, tf, ca, cs, st, N, pg, E, tc = part_a.TOWERS[name]
    n = len(T)
    S = st * 453.59237 / 60 / (gpm * 3.785411784)
    fw, fa, fs = 1 - (ca + cs) * 1e-6, ca * 1e-6 / 0.017031, cs * 1e-6 / 0.03408
    ptop = pg * 6894.757 + 101325
    hf = liquid_a(f2k(tf), fw, fa, fs)[3]
    q = [liquid_a(T[j], L[j], la[j], ls[j]) for j in range(n)]
    bal = eq = 0.0
    for j in range(n):
        P = ptop + 700.0 * N * (1 - j / (N - 1)) if j < N else ptop
        w0, a0, s0, h0 = (S, 0.0, 0.0, S * 2.78e6) if j == 0 else (V[j - 1], va[j - 1], vs[j - 1], V[j - 1] * hvap(T[j - 1]))
        w, a, s, h = w0, a0, s0, h0
        if j + 1 < n:
            w, a, s, h = w + L[j + 1], a + la[j + 1], s + ls[j + 1], h + q[j + 1][3]
        if j == N - 1:
            w, a, s, h = w + fw, a + fa, s + fs, h + hf
        bal = max(bal, abs((L[j] + V[j]) / w - 1), abs((la[j] + va[j]) / a - 1), abs((ls[j] + vs[j]) / s - 1))
        if j < N:
            bal = max(bal, abs((q[j][3] + V[j] * hvap(T[j])) / h - 1))
        steam = V[j] / 0.018015
        pa, ps, pw = q[j][:3]
        e = E if j < N else 1.0
        for v, v0, p in ((va[j], a0, pa), (vs[j], s0, ps)):
            r0 = v0 / (w0 / 0.018015)
            eq = max(eq, abs((r0 + e * (p / pw - r0)) / (v / steam) - 1))
        total = pw + pa + ps if bubble else pw * (1 + (va[j] + vs[j]) / steam)
        eq = max(eq, abs(total / P - 1))
    r = tw.report()
    print(f"{name:4s} {'b' if bubble else 'a'}  NH3 {r['nh3']:.5g} H2S {r['h2s']:.5g} T {r['Tb']:.3f} {r['Tt']:.3f} resid {nr:.0e} "
          f"| balances {bal:.1e}  equilibrium, efficiency, pressure {eq:.1e}", flush=True)


def regen(i):
    w, s, c, t1, tc, st, bound, E = part_b.RUNS[i]
    lost = part_b.lost_share(False)
    rg, nr = dea(i, lost, True)
    T, L, ss, cc, V, vs, vc = rg.unpack(rg.x)
    n, nam, Q = len(T), w / 0.10514, st * part_b.latent()[0] * (1 - lost)
    q = [liquid_am("DEA", T[j], w, L[j], ss[j], cc[j], bound) for j in range(n)]
    hf = liquid_am("DEA", t1 + 273.15, w, 1 - w, s, c, bound)["H"]
    bal = eq = 0.0
    for j in range(n):
        P = 225325.0 - 30000.0 * j / (n - 1)
        a, b, d, h = (0.0, 0.0, 0.0, Q) if j == 0 else (V[j - 1], vs[j - 1], vc[j - 1], V[j - 1] * hvap(T[j - 1]))
        c0 = d
        if j == n - 1:
            a, b, d, h = a + 1 - w + V[j], b + nam * s, d + nam * c, h + hf + V[j] * hliq(tc + 273.15)
        else:
            a, b, d, h = a + L[j + 1], b + nam * ss[j + 1], d + nam * cc[j + 1], h + q[j + 1]["H"]
        steam = V[j] / 0.018015
        bal = max(bal, abs((L[j] + V[j]) / a - 1), abs((nam * ss[j] + vs[j]) / b - 1), abs((nam * cc[j] + vc[j]) / d - 1),
                  abs(q[j]["H"] + V[j] * hvap(T[j]) - h) / Q)
        e = 1.0 if j == 0 else E
        eq = max(eq, abs(steam * q[j]["ps"] / q[j]["pw"] / vs[j] - 1),
                 abs((c0 + e * (steam * q[j]["pc"] / q[j]["pw"] - c0)) / vc[j] - 1),
                 abs((q[j]["pw"] + q[j]["ps"] + q[j]["pc"]) / P - 1))
    print(f"run {i} b {rg.summary()} | balances {bal:.1e}  equilibrium, efficiency, pressure {eq:.1e}", flush=True)


if sys.argv[1] == "a":
    for name in sys.argv[2:] or part_a.TOWERS:
        for bubble in (False, True):
            tower(name, bubble)
else:
    for i in part_b.RUNS:
        regen(i)
    t = RatioTower("63", bubble=True)
    nr = t.solve(via_a=True)
    print("tower 63 (b), started from its solution under (a):", {k: float(f"{v:.6g}") for k, v in t.report().items()}, f"{nr:.0e}")
