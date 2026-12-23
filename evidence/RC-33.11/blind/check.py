"""Second look at the solutions with scalar code written apart from the solver:
original units, brentq for the speciation, numerical slopes for every heat. Usage: check.py a|b|c"""
import sys
from math import exp, log, log10
import numpy as np
from scipy.optimize import brentq
from common import psat, hliq, hvap, R, f2k, k2f, newton
np.seterr(all="ignore")


def ddu(fun, T):
    """slope of fun(T) with 1/T"""
    u, e = 1 / T, 1e-7
    return (fun(1 / (u + e)) - fun(1 / (u - e))) / (2 * e)


# ---- part A
def w_ln(T):
    t = 1.8 * T
    p = lambda A, B, C=0, D=0, E=0: A + B / t + C / t**2 + D / t**3 + E / t**4
    return (p(-293.88, 683858, -6.27125e8, 2.5551e11, -3.91757e13), p(-657.965, 1649360, -15.8964e8, 6.72472e11, -10.6043e13),
            p(39.5554, -177822, 1.843e8, -0.8541e11, 1.4292e13), p(1.587, 11160))


def liquid_a(T, kgw, mola, mols):
    m = kgw + 0.017031 * mola + 0.03408 * mols
    na, ns = mola / m, mols / m
    k1, k2, kw, k4 = map(exp, w_ln(T))

    def sp(h):
        a = na / (1 + k4 * h)
        s = ns / (1 + k1 / h + k1 * k2 / h / h)
        return a, s, na - a, k1 * s / h, k1 * k2 * s / h / h, kw / h
    bal = lambda x: (lambda a, s, n4, hs, s2, oh: n4 + exp(x) - oh - hs - 2 * s2)(*sp(exp(x)))
    h = exp(brentq(bal, -40, -2, xtol=1e-14, rtol=1e-14))
    a, s, n4, hs, s2, oh = sp(h)
    lpa = lambda T: 178.339 - 15517.91 / (1.8 * T) - 25.6767 * log(1.8 * T) + 0.01966 * 1.8 * T + (131.4 / (1.8 * T) - 0.1682) * a + 0.06 * ns
    lps = lambda T: 100.684 - 24.6254e4 / (1.8 * T) + 2.39029e8 / (1.8 * T)**2 - 1.01898e11 / (1.8 * T)**3 + 1.59734e13 / (1.8 * T)**4 - 0.05 * a
    nw = kgw / m / 0.018015
    pw = psat(T) * nw / (nw + a + s + n4 + hs + s2 + oh + h)
    d = [ddu(lambda T, i=i: w_ln(T)[i], T) for i in range(4)]
    # gas -> dissolved -> ions; molecular solubility rises as ln p falls
    H = R * (na * ddu(lpa, T) + ns * ddu(lps, T) - (hs + s2) * d[0] - s2 * d[1] - oh * d[2] - n4 * d[3])
    return a * exp(lpa(T)) * 6894.757, s * exp(lps(T)) * 6894.757, pw, kgw * hliq(T) + m * H


def check_a():
    from part_a import Tower, TOWERS
    for name in TOWERS:
        tw = Tower(name)
        tw.solve()
        T, L, la, ls, V, va, vs = tw.unpack(tw.x)
        n, N = tw.n, tw.N
        gpm, tf, ca, cs, st, _, pg, E, tc = TOWERS[name]
        S = st * 453.59237 / 60 / (gpm * 3.785411784)
        fa, fs = ca * 1e-6 / 0.017031, cs * 1e-6 / 0.03408
        ptop = (pg + 14.696) * 6894.757
        hf = liquid_a(f2k(tf), 1 - (ca + cs) * 1e-6, fa, fs)[3]
        worst = dict(water=0, gas=0, heat=0, pressure=0, murphree=0)
        q = [liquid_a(T[j], L[j], la[j], ls[j]) for j in range(n)]
        for j in range(n):
            P = ptop + 700.0 * N * (1 - j / (N - 1)) if j < N else ptop
            wi, ai, si, hi = (S, 0, 0, S * 2.78e6) if j == 0 else (V[j - 1], va[j - 1], vs[j - 1], V[j - 1] * hvap(T[j - 1]))
            v0a, v0s = ai, si
            if j + 1 < n:
                wi, ai, si, hi = wi + L[j + 1], ai + la[j + 1], si + ls[j + 1], hi + q[j + 1][3]
            if j == N - 1:
                wi, ai, si, hi = wi + 1 - (ca + cs) * 1e-6, ai + fa, si + fs, hi + hf
            up = lambda k, x: worst.__setitem__(k, max(worst[k], abs(x)))
            up("water", (L[j] + V[j]) / wi - 1)
            up("gas", (la[j] + va[j]) / ai - 1)
            up("gas", (ls[j] + vs[j]) / si - 1)
            if j < N:
                up("heat", (q[j][3] + V[j] * hvap(T[j])) / hi - 1)
            mv = V[j] / 0.018015
            up("pressure", P * mv / (mv + va[j] + vs[j]) / q[j][2] - 1)
            e = E if j < N else 1.0
            up("murphree", (v0a + e * (mv * q[j][0] / q[j][2] - v0a)) / va[j] - 1)
            up("murphree", (v0s + e * (mv * q[j][1] / q[j][2] - v0s)) / vs[j] - 1)
        print(name, {k: f"{v:.1e}" for k, v in worst.items()}, flush=True)


# ---- parts B and C
def lnks(kind, T, A, load):
    if kind == "DEA":
        g = lambda a, b: a + b * (1 / T - 1 / 350)
        return g(3.5541, 3339.4), g(4.4243, 7261.4), g(4.3943, 5641.7)
    lg = lambda a0, a1, a2, a3, a4: a0 + a1 * T + a2 / T + a3 * log10(T) + a4 / T**2
    k1c = lg(107.8871, 0.03252849, -5151.79, -38.92561, 563713.9) - lg(464.1965, 0.09344813, -26986.16, -165.75951, 2248628.9)
    k1s = -lg(-11.17, 0.02386, 3279.0, 0, 0)
    ks = 2.9718 + 2851.7 * (1 / T - 1 / 350)
    up = 1.2676 * load - 0.0864 * (A - 3)
    return ks + up, -1e3, ks + log(10) * (k1c - k1s) - 0.715 + up


def liquid_am(kind, T, w, kgw, s, c, bound):
    """per kg of solution without gas at the start; w kg of amine, kgw kg of water."""
    M, c0, c1 = (0.10514, 269.0, 1.06) if kind == "DEA" else (0.11916, 279.0, 1.16)
    A = 1030 * (w / (w + kgw)) / M / 1000
    S, C, B = s * A, c * A, bound * A
    Ks, Kc, Kb = map(exp, lnks(kind, T, A, s + c))

    def hof(f):
        qs, qc = Ks * f, (Kc * f + Kb) * f
        return brentq(lambda h: h - B - S * qs / (h + qs) - C * qc / (h + qc), B * 0.5, B + S + C + 1e-9, xtol=1e-16, rtol=1e-14)
    fun = lambda f: f + hof(f) + C * Kc * f * f / (hof(f) + (Kc * f + Kb) * f) - A
    f = brentq(fun, 1e-9 * A, A, xtol=1e-16, rtol=1e-14)
    h = hof(f)
    hs = S * Ks * f / (h + Ks * f)
    D = h + (Kc * f + Kb) * f
    carb, bic = C * Kc * f * f / D, C * Kb * f / D
    ms, mc = S * h / (h + Ks * f), C * h / D
    b = [ddu(lambda T, i=i: lnks(kind, T, A, s + c)[i], T) for i in range(3)]
    k = 1 / T - 1 / 298.15
    Hc = 3.3e-4 * exp(2400 * k)
    ps, pc = ms * 1000 / (1.0e-3 * exp(2100 * k)), mc * 1000 / Hc
    n = w / M
    heat = R * (hs / A * b[0] + carb / A * b[1] + bic / A * b[2] + s * 2100 + c * 2400) * n
    d = T - 303.2
    nw = kgw / 0.018015
    return dict(ps=ps, pc=pc, pw=psat(T) * nw / (nw + n), f=f, Hc=Hc, H=kgw * hliq(T) + n * (c0 * d + c1 * d * d / 2) - heat)


def check_regen(kind, rg, w, s, c, Tin, Tc, Q, bound, E, Pr, Pt):
    T, L, ss, cc, V, vs, vc = rg.unpack(rg.x)
    n = len(T)
    M = 0.10514 if kind == "DEA" else 0.11916
    nam = w / M
    q = [liquid_am(kind, T[j], w, L[j], ss[j], cc[j], bound) for j in range(n)]
    hf = liquid_am(kind, Tin, w, 1 - w, s, c, bound)["H"]
    worst = dict(water=0, gas=0, heat=0, pressure=0, h2s=0, co2=0)
    up = lambda k, x: worst.__setitem__(k, max(worst[k], abs(x)))
    for j in range(n):
        P = Pr + (Pt - Pr) * j / (n - 1)
        wi, si, ci, hi = (0, 0, 0, Q) if j == 0 else (V[j - 1], vs[j - 1], vc[j - 1], V[j - 1] * hvap(T[j - 1]))
        c0 = ci
        if j == n - 1:
            wi, si, ci, hi = wi + 1 - w + V[j], si + nam * s, ci + nam * c, hi + hf + V[j] * hliq(Tc)
        else:
            wi, si, ci, hi = wi + L[j + 1], si + nam * ss[j + 1], ci + nam * cc[j + 1], hi + q[j + 1]["H"]
        mv = V[j] / 0.018015
        up("water", (L[j] + V[j]) / wi - 1)
        up("gas", (nam * ss[j] + vs[j]) / si - 1)
        up("gas", (nam * cc[j] + vc[j]) / ci - 1)
        up("heat", (q[j]["H"] + V[j] * hvap(T[j]) - hi) / Q)
        up("pressure", P * mv / (mv + vs[j] + vc[j]) / q[j]["pw"] - 1)
        up("h2s", mv * q[j]["ps"] / q[j]["pw"] / vs[j] - 1)
        e = 1.0 if j == 0 else E
        up("co2", (c0 + e * (mv * q[j]["pc"] / q[j]["pw"] - c0)) / vc[j] - 1)
    return {k: f"{v:.1e}" for k, v in worst.items()}


def check_b():
    from part_b import run, RUNS, lost_share, latent, PTOP, PREB
    lost = lost_share(False)
    for i in RUNS:
        w, s, c, t1, tc, st, bound, E = RUNS[i]
        rg, nr = run(i, lost)
        print("run", i, check_regen("DEA", rg, w, s, c, t1 + 273.15, tc + 273.15, st * latent()[0] * (1 - lost), bound, E,
                                    90000 + 101325 + 34000, 90000 + 101325 + 4000), flush=True)


def check_c(tests):
    from part_c import Loop, TESTS
    for t in tests:
        lp = Loop(t)
        lp.solve(np.log([1.5e-3, 1.8e-11]))
        mm, ys, yc, tg, psia, gpm, ts, w, sh, res, rf, cf, pr, lb = TESTS[t]
        x = lp.ab.x
        T, s, c, gs, gc = (x[:, 0],) + tuple(np.exp(x[:, i]) for i in range(1, 5))
        G = mm * 1e6 * 0.028316846592 / 86400 * 101325 / (R * 288.7055555555556)
        iner = G * (1 - (ys + yc) / 100)
        vol = gpm * 3.785411784e-3 / 60
        rho_a = 1030 * w / 0.11916
        q = [liquid_am("MDEA", T[j], w, 1 - w, s[j], c[j], 0.0272) for j in range(7)]
        q0 = liquid_am("MDEA", f2k(ts), w, 1 - w, lp.ab.s0, lp.ab.c0, 0.0272)
        worst = dict(h2s_bal=0, co2_bal=0, heat=0, h2s_eq=0, rate=0)
        up = lambda k, v: worst.__setitem__(k, max(worst[k], abs(v)))
        flow, trays, stages = 0.0, [6, 6, 8], [2, 2, 3]
        for j in range(7):
            k = 0 if j < 2 else 1 if j < 4 else 2
            new = vol * sh[k] / 100 if j in (0, 2, 4) else 0.0
            old, flow = flow, flow + new
            gi = (gs[j + 1], gc[j + 1], T[j + 1]) if j < 6 else (G * ys / 100, G * yc / 100, f2k(tg))
            sin = old * rho_a * (s[j - 1] if j else 0) + new * rho_a * lp.ab.s0
            cin = old * rho_a * (c[j - 1] if j else 0) + new * rho_a * lp.ab.c0
            hin = old * 1030 * (q[j - 1]["H"] if j else 0) + new * 1030 * q0["H"]
            tot = iner + gs[j] + gc[j]
            P = psia * 6894.757
            up("h2s_bal", (flow * rho_a * s[j] + gs[j]) / (sin + gi[0]) - 1)
            up("co2_bal", (flow * rho_a * c[j] + gc[j]) / (cin + gi[1]) - 1)
            up("heat", (hin + (iner + gi[0] + gi[1]) * 38 * (gi[2] - T[j]) - flow * 1030 * q[j]["H"]) / (flow * 1030 * 1e4))
            up("h2s_eq", P * gs[j] / tot / q[j]["ps"] - 1)
            r = 2.26e-4 * q[j]["f"] * 1000 * flow * res[k] * trays[k] / stages[k] * q[j]["Hc"] * (P * gc[j] / tot - q[j]["pc"])
            up("rate", (gi[1] - gc[j]) / r - 1)
        print("test", t, "absorber", {k: f"{v:.1e}" for k, v in worst.items()})
        T2 = brentq(lambda T: psat(T) - pr * 6894.757, 300, 500)
        Q = lb * 0.45359237 / (3.785411784 * 1.03) * (hvap(T2) - hliq(T2))
        print("       regenerator", check_regen("MDEA", lp.rg, w, s[-1], c[-1], f2k(rf), f2k(cf), Q, 0.0272, 1.0,
                                                 pr * 6894.757, pr * 6894.757 - 25000), flush=True)
        # other starting points for the absorber at the same lean solution
        base = lp.ab.x.copy()
        for dT, ds in ((25.0, 0.0), (0.0, 2.0), (-5.0, -1.0)):
            x0 = base.copy()
            x0[:, 0] += dT
            x0[:, 1] += ds
            x0[:, 3] += ds
            nr = lp.ab.solve(lp.ab.s0, lp.ab.c0, x0)
            print(f"       start moved by {dT} K, ln {ds}: residual {nr:.0e}, largest change {np.abs(lp.ab.x - base).max():.1e}", flush=True)


if __name__ == "__main__":
    {"a": check_a, "b": check_b, "c": lambda: check_c(sys.argv[2:] or "abc")}[sys.argv[1]]()
