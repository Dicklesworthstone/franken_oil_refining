"""Amine solutions (parts B and C): equilibrium, heat of solution, and the regenerator column."""
import numpy as np
from common import *

RHO = 1030.0
OPT = dict(molecular_heat=False, bound_in_loading=0.0)      # other readings, see result.md
H0S, KS_, H0C, KC_ = 1.0e-3, 2100.0, 3.3e-4, 2400.0
LN10 = np.log(10.0)


def assoc(a, T):
    """log10 K and d log10 K / d(1/T)."""
    a0, a1, a2, a3, a4 = a
    return (a0 + a1 * T + a2 / T + a3 * np.log10(T) + a4 / T**2,
            -a1 * T**2 + a2 - a3 * T / LN10 + 2 * a4 / T)


A_HCO3 = (107.8871, 0.03252849, -5151.79, -38.92561, 563713.9)
A_CO2 = (464.1965, 0.09344813, -26986.16, -165.75951, 2248628.9)
A_H2S = (-11.17, 0.02386, 3279.0, 0.0, 0.0)


class DEA:
    M = 0.10514
    c0, c1 = 269.0, 1.06

    def lnk(self, T, A, load):
        """ln K_s, K_c, K_b and their slopes with 1/T."""
        u = 1 / T - 1 / 350.0
        o = np.ones_like(T)
        return ((3.5541 + 3339.4 * u, 4.4243 + 7261.4 * u, 4.3943 + 5641.7 * u),
                (3339.4 * o, 7261.4 * o, 5641.7 * o))


class MDEA:
    M = 0.11916
    c0, c1 = 279.0, 1.16

    def lnk(self, T, A, load):
        u = 1 / T - 1 / 350.0
        o = np.ones_like(T)
        ks = 2.9718 + 2851.7 * u
        l1, d1 = assoc(A_HCO3, T)
        l2, d2 = assoc(A_CO2, T)
        l3, d3 = assoc(A_H2S, T)
        # K1(CO2) = K(HCO3)/K(CO2),  K1(H2S) = 1/K(H2S)
        kb = ks + LN10 * ((l1 - l2) + l3) - 0.715
        bb = 2851.7 + LN10 * (d1 - d2 + d3)
        raise_ = 1.2676 * (load + OPT['bound_in_loading']) - 0.0864 * (A - 3.0)
        return (ks + raise_, -np.inf * o, kb + raise_), (2851.7 * o, 0 * o, bb)


def speciate(am, T, A, s, c, bound):
    """A kmol/m3; s, c, bound per mole of amine. Works per mole of amine: f, h as shares of A."""
    lk, sl = am.lnk(T, A, s + c)
    Ks, Kc, Kb = np.exp(lk[0]), np.exp(lk[1]) * A, np.exp(lk[2])
    # q_s = Ks f, q_c = (Kc' f + Kb) f, all concentrations divided by A

    def parts(f, h):
        qs, qc = Ks * f, (Kc * f + Kb) * f
        hs = s * qs / (h + qs)
        carb = c * Kc * f**2 / (h + qc)
        bic = c * Kb * f / (h + qc)
        return hs, carb, bic

    def h_of_f(f):      # charges: monotone in h
        lo, hi = bound * np.ones_like(f), bound + s + c
        h = 0.5 * (lo + hi)
        for _ in range(100):
            qs, qc = Ks * f, (Kc * f + Kb) * f
            v = h - bound - s * qs / (h + qs) - c * qc / (h + qc)
            d = 1 + s * qs / (h + qs)**2 + c * qc / (h + qc)**2
            lo, hi = np.where(v < 0, h, lo), np.where(v < 0, hi, h)
            hn = h - v / d
            hn = np.where((hn > lo) & (hn < hi), hn, 0.5 * (lo + hi))
            done = np.abs(hn / h - 1).max() < 1e-14
            h = hn
            if done:
                break
        return h

    def total(f):
        h = h_of_f(f)
        return f + h + parts(f, h)[1] - 1.0, h

    # Newton on (ln f, ln h) with an analytic Jacobian after a short bisection on f
    lo, hi = np.full_like(T, 1e-12), np.ones_like(T)
    f = 0.5 * (lo + hi)
    for _ in range(5):
        v, h = total(f)
        lo, hi = np.where(v < 0, f, lo), np.where(v < 0, hi, f)
        f = 0.5 * (lo + hi)
    h = h_of_f(f)
    ok = False
    for _ in range(40):
        qs, qc = Ks * f, (Kc * f + Kb) * f
        ds, dc = h + qs, h + qc
        hs, carb, bic = s * qs / ds, c * Kc * f**2 / dc, c * Kb * f / dc
        r1 = h - bound - hs - carb - bic
        r2 = f + h + carb - 1.0
        dqc = (2 * Kc * f + Kb) * f                      # d q_c / d ln f
        a11 = -s * qs * h / ds**2 - c * dqc * h / dc**2      # d r1 / d ln f
        a12 = h + s * qs * h / ds**2 + c * qc * h / dc**2    # d r1 / d ln h
        a21 = f + carb * (2 - dqc / dc)
        a22 = h - carb * h / dc
        det = a11 * a22 - a12 * a21
        dx, dy = (-r1 * a22 + r2 * a12) / det, (-r2 * a11 + r1 * a21) / det
        f = f * np.exp(np.clip(dx, -0.7, 0.7))
        h = h * np.exp(np.clip(dy, -0.7, 0.7))
        if max(np.abs(dx).max(), np.abs(dy).max()) < 1e-13:
            ok = True
            break
    if not ok:                                               # plain nested bisection as a net
        lo, hi = np.full_like(T, 1e-12), np.ones_like(T)
        for _ in range(60):
            f = 0.5 * (lo + hi)
            v, h = total(f)
            lo, hi = np.where(v < 0, f, lo), np.where(v < 0, hi, f)
    hs, carb, bic = parts(f, h)
    ms, mc = s - hs, c - carb - bic
    qs, qc = Ks * f, (Kc * f + Kb) * f
    ms, mc = s * h / (h + qs), c * h / (h + qc)
    heat = R * (hs * sl[0] + carb * sl[1] + bic * sl[2] + s * KS_ + c * KC_)   # J per mole of amine
    if OPT["molecular_heat"]:
        heat = R * (hs * sl[0] + carb * sl[1] + bic * sl[2] + ms * KS_ + mc * KC_)
    kap = 1 / T - 1 / 298.15
    Hs, Hc = H0S * np.exp(KS_ * kap), H0C * np.exp(KC_ * kap)
    ps, pc = ms * A * 1000 / Hs, mc * A * 1000 / Hc
    return dict(f=f, h=h, hs=hs, carb=carb, bic=bic, ms=ms, mc=mc, ps=ps, pc=pc, heat=heat, Hc=Hc)


def amine_sens(am, T):          # J/mol of amine, zero at 303.2 K
    d = T - 303.2
    return am.c0 * d + 0.5 * am.c1 * d * d


class Regenerator:
    """Stage 0 is the reboiler. Basis: 1 kg of solution without gas.
    Unknowns: T, ln(kg water), ln s, ln c of the liquid; ln(kg steam), ln(mol H2S), ln(mol CO2) of the vapor."""

    def __init__(self, am, w, s, c, Tin, Tcond, Q, nst, Ptop, Preb, bound, E, dilute=True):
        self.am, self.w, self.s, self.c = am, w, s, c
        self.n = nst + 1
        self.P = np.linspace(Preb, Ptop, self.n)
        self.Tin, self.Tcond, self.Q, self.bound = Tin, Tcond, Q, bound
        self.E0 = E
        self.nam = w / am.M
        self.water = 1 - w
        self.dilute = dilute
        self.setE(E)

    def setE(self, E):
        self.E = np.full(self.n, E, float)
        self.E[0] = 1.0

    def conc(self, L):
        m = self.w + L if self.dilute else np.ones_like(L)
        return RHO * self.w / m / self.am.M / 1000.0

    def feed(self):
        o = np.ones(1)
        q = speciate(self.am, self.Tin * o, self.conc(self.water * o), self.s * o, self.c * o, self.bound)
        return self.water * hliq(self.Tin) + self.nam * (amine_sens(self.am, self.Tin) - q["heat"][0])

    def unpack(self, x):
        return (x[:, 0],) + tuple(np.exp(x[:, i]) for i in range(1, 7))

    def parts(self, x):
        T, L, s, c, V, vs, vc = self.unpack(x)
        n = self.n
        q = speciate(self.am, T, self.conc(L), s, c, self.bound)
        HL = L * hliq(T) + self.nam * (amine_sens(self.am, T) - q["heat"])
        HV = V * hvap(T)
        nw = L / MW
        pw = psat(T) * nw / (nw + self.nam)
        ls, lc = self.nam * s, self.nam * c
        Lin = dict(w=np.append(L[1:], self.water + V[-1]), s=np.append(ls[1:], self.nam * self.s),
                   c=np.append(lc[1:], self.nam * self.c), H=np.append(HL[1:], self.Hfeed + V[-1] * hliq(self.Tcond)))
        Vin = dict(w=np.append(0, V[:-1]), s=np.append(0, vs[:-1]), c=np.append(0, vc[:-1]), H=np.append(self.Q, HV[:-1]))
        return q, HL, HV, pw, ls, lc, Lin, Vin

    def F(self, x):
        T, L, s, c, V, vs, vc = self.unpack(x)
        q, HL, HV, pw, ls, lc, Lin, Vin = self.parts(x)
        r = np.empty_like(x)
        Vm = V / MW
        es, ec = Vm * q["ps"] / pw, Vm * q["pc"] / pw
        r[:, 0] = np.log((Lin["w"] + Vin["w"]) / (L + V))
        r[:, 1] = np.log((Lin["s"] + Vin["s"]) / (ls + vs))
        r[:, 2] = np.log((Lin["c"] + Vin["c"]) / (lc + vc))
        r[:, 3] = np.log(es / vs)
        r[:, 4] = (Vin["c"] + self.E * (ec - Vin["c"]) - vc) / (vc + Vin["c"])
        r[:, 5] = np.log(self.P * Vm / (Vm + vs + vc) / pw)
        r[:, 6] = (Lin["H"] + Vin["H"] - HL - HV) / self.Q
        return r

    def start(self, k):
        n = self.n
        T = tsat(self.P) + 1.0
        V = np.full(n, 0.6 * self.Q / 2.2e6)
        L = self.water + V
        L[0] = self.water
        fr = np.linspace(0, 1, n)
        s, c = self.s * 10 ** (-k * (1 - fr)), self.c * 10 ** (-k * (1 - fr))
        return np.column_stack([T, np.log(L), np.log(s), np.log(c), np.log(V),
                                np.log(self.nam * s), np.log(self.nam * c)])

    def solve(self, x0=None, verbose=False):
        self.Hfeed = self.feed()
        step = [8.0] + [1.0] * 6
        tries = []
        if x0 is not None:
            tries.append((x0, [self.E0]))
        for k in (1.0, 2.0, 0.5):
            tries.append((self.start(k), [self.E0]))
            tries.append((self.start(k), [0.9, 0.7, 0.5, 0.4, self.E0]))
        for x, path in tries:
            for e in path:
                self.setE(e)
                x, nr = newton(self.F, x, step, itmax=40, verbose=verbose)
                if not nr < 1e-8:
                    break
            if nr < 1e-8:
                break
        self.setE(self.E0)
        self.x = x
        return nr

    def closure(self):
        x = self.x
        T, L, s, c, V, vs, vc = self.unpack(x)
        q, HL, HV, pw, ls, lc, Lin, Vin = self.parts(x)
        rel = lambda a, b: np.abs(a / b - 1).max()
        st = [rel(Lin["w"] + Vin["w"], L + V), rel(Lin["s"] + Vin["s"], ls + vs), rel(Lin["c"] + Vin["c"], lc + vc),
              np.abs((Lin["H"] + Vin["H"] - HL - HV) / self.Q).max()]
        cond = HV[-1] - V[-1] * hliq(self.Tcond)
        ov = [abs(self.water / L[0] - 1), abs(self.nam * self.s / (ls[0] + vs[-1]) - 1),
              abs(self.nam * self.c / (lc[0] + vc[-1]) - 1), abs((self.Hfeed + self.Q - HL[0] - cond) / self.Q)]
        return max(st), max(ov)

    def summary(self):
        T, L, s, c, V, vs, vc = self.unpack(self.x)
        return dict(lean_s=s[0], lean_c=c[0], reflux=V[-1], Ttop=T[-1] - 273.15, Treb=T[0] - 273.15)
