"""Part A: sour water strippers, Wilson 1980 equilibrium, simultaneous solution of all trays.

Basis: 1 kg of feed. Tray 0 is the lowest. Unknowns of a tray:
T, ln(kg water in liquid leaving), ln(mol NH3), ln(mol H2S) in that liquid, ln(kg steam), ln(mol NH3), ln(mol H2S) in vapor leaving.
"""
import sys
import numpy as np
from common import *

M_A, M_S = 0.017031, 0.03408
KC = np.array([
    [-293.88, 683858, -6.27125e8, 2.5551e11, -3.91757e13],
    [-657.965, 1649360, -15.8964e8, 6.72472e11, -10.6043e13],
    [39.5554, -177822, 1.843e8, -0.8541e11, 1.4292e13],
    [1.587, 11160, 0, 0, 0]])


def lnk(i, T):
    u = 1 / T
    A, B, C, D, E = KC[i]
    return A + u * (B + u * (C + u * (D + u * E)))


def slope(i, T):  # d ln K / d(1/T[K]), T in Rankine
    u = 1 / T
    A, B, C, D, E = KC[i]
    return (B + u * (2 * C + u * (3 * D + u * 4 * E))) / 1.8


def speciate(T, na, ns):
    """T in kelvin, na, ns per kg of solution."""
    t = T * 1.8
    K1, K2, KW, K4 = (np.exp(lnk(i, t)) for i in range(4))
    lo, hi = np.full_like(T, -45.0), np.full_like(T, 0.0)

    def g(x):
        h = np.exp(x)
        a = na / (1 + K4 * h)
        s = ns / (1 + K1 / h + K1 * K2 / h**2)
        nh4, hs, s2, oh = K4 * h * a, K1 * s / h, K1 * K2 * s / h**2, KW / h
        val = nh4 + h - oh - hs - 2 * s2
        # derivative with respect to ln h
        dnh4 = nh4 * a / na
        q1, q2 = K1 / h, K1 * K2 / h**2
        den = 1 + q1 + q2
        dhs = ns * q1 / den * (-1 + (q1 + 2 * q2) / den)
        ds2 = ns * q2 / den * (-2 + (q1 + 2 * q2) / den)
        return val, dnh4 + h + oh - dhs - 2 * ds2, (h, a, s, nh4, hs, s2, oh)

    x = 0.5 * (lo + hi)
    for k in range(100):
        v, d, _ = g(x)
        lo = np.where(v < 0, x, lo)
        hi = np.where(v < 0, hi, x)
        xn = x - v / d
        bad = ~((xn > lo) & (xn < hi))
        xn = np.where(bad, 0.5 * (lo + hi), xn)
        if np.abs(xn - x).max() < 1e-12:
            x = xn
            break
        x = xn
    return g(x)[2]


def props(T, na, ns):
    """Equilibrium partial pressures (Pa) and the enthalpy of the gases in solution (J per kg of solution,
    gases at any temperature counted as zero)."""
    t = T * 1.8
    h, a, s, nh4, hs, s2, oh = speciate(T, na, ns)
    pa = a * np.exp(178.339 - 15517.91 / t - 25.6767 * np.log(t) + 0.01966 * t + (131.4 / t - 0.1682) * a + 0.06 * ns)
    ps = s * np.exp(100.684 - 24.6254e4 / t + 2.39029e8 / t**2 - 1.01898e11 / t**3 + 1.59734e13 / t**4 - 0.05 * a)
    nw = (1 - M_A * na - M_S * ns) / MW
    xw = nw / (nw + h + a + s + nh4 + hs + s2 + oh)
    pw = psat(T) * xw
    sa = (-15517.91 + 25.6767 * t - 0.01966 * t**2 + 131.4 * a) / 1.8
    ss = (-24.6254e4 + 2 * 2.39029e8 / t - 3 * 1.01898e11 / t**2 + 4 * 1.59734e13 / t**3) / 1.8
    H = R * (na * sa + ns * ss - nh4 * slope(3, t) - (hs + s2) * slope(0, t) - s2 * slope(1, t) - oh * slope(2, t))
    return pa * PSI, ps * PSI, pw, H


def liquid_enthalpy(T, L, la, ls):
    m = L + la * M_A + ls * M_S
    return L * hliq(T) + m * props(T, la / m, ls / m)[3]


HSTEAM = 2.78e6
TOWERS = {  # gpm, feed F, NH3, H2S ppm, steam klb/h, trays, psig, E, condenser F
    "54A": (50, 224, 215, 417, 1.4, 5, 6, 0.343, None),
    "63": (94, 214, 767, 1325, 1.4, 22, 8, 0.343, None),
    "9": (167, 236, 2150, 2560, 11.0, 10, 17, 0.407, None),
    "58": (28, 145, 4400, 2300, 5.7, 8, 0.5, 0.407, None),
    "47": (50, 210, 1000, 2550, 6.0, 19, 1.5, 0.407, None),
    "14": (80, 235, 1200, 2000, 4.75, 6, 10, 0.372, 223.0)}


class Tower:
    def __init__(self, name, bubble=False, noheat=False, dp_plain=False):
        gpm, tf, ca, cs, st, N, pg, E, tc = TOWERS[name]
        self.name, self.N, self.E0 = name, N, E
        self.S = st * 1000 * LB / 60 / (gpm * GAL)      # kg steam per kg of feed
        self.Tf = f2k(tf)
        self.fa, self.fs = ca * 1e-6 / M_A, cs * 1e-6 / M_S
        self.fw = 1 - (ca + cs) * 1e-6
        ptop = pg * PSI + ATM
        self.P = np.linspace(ptop + 700.0 * N, ptop, N)
        if dp_plain:
            self.P = ptop + 700.0 * np.arange(N - 1, -1, -1)
        self.Tc = None if tc is None else f2k(tc)
        if self.Tc is not None:
            self.P = np.append(self.P, ptop)
        self.n = len(self.P)
        self.hf = liquid_enthalpy(np.array([self.Tf]), np.array([self.fw]), np.array([self.fa]), np.array([self.fs]))[0]
        self.bubble, self.noheat = bubble, noheat

    def unpack(self, x):
        return (x[:, 0],) + tuple(np.exp(x[:, i]) for i in range(1, 7))

    def flows_in(self, x):
        T, L, la, ls, V, va, vs = self.unpack(x)
        n, N = self.n, self.N
        m = L + la * M_A + ls * M_S
        pa, ps, pw, H = props(T, la / m, ls / m)
        HL = L * hliq(T) + (0 if self.noheat else m * H)
        HV = V * hvap(T)
        z = np.zeros(n)
        inn = dict(w=z.copy(), a=z.copy(), s=z.copy(), H=z.copy())
        inn["w"][:-1] += L[1:]; inn["a"][:-1] += la[1:]; inn["s"][:-1] += ls[1:]; inn["H"][:-1] += HL[1:]
        vin = dict(w=np.append(self.S, V[:-1]), a=np.append(0, va[:-1]), s=np.append(0, vs[:-1]),
                   H=np.append(self.S * HSTEAM, HV[:-1]))
        inn["w"][N - 1] += self.fw; inn["a"][N - 1] += self.fa; inn["s"][N - 1] += self.fs
        inn["H"][N - 1] += self.hf_used()
        return inn, vin, (pa, ps, pw, HL, HV)

    def hf_used(self):
        return self.fw * hliq(self.Tf) if self.noheat else self.hf

    def F(self, x):
        T, L, la, ls, V, va, vs = self.unpack(x)
        inn, vin, (pa, ps, pw, HL, HV) = self.flows_in(x)
        E = np.full(self.n, self.E)
        if self.Tc is not None:
            E[-1] = 1.0
        r = np.empty_like(x)
        r[:, 0] = np.log((inn["w"] + vin["w"]) / (L + V))
        r[:, 1] = np.log((inn["a"] + vin["a"]) / (la + va))
        r[:, 2] = np.log((inn["s"] + vin["s"]) / (ls + vs))
        Vm = V / MW
        ea, es = Vm * pa / pw, Vm * ps / pw
        r[:, 3] = (vin["a"] + E * (ea - vin["a"]) - va) / (va + vin["a"])
        r[:, 4] = (vin["s"] + E * (es - vin["s"]) - vs) / (vs + vin["s"])
        if self.bubble:
            r[:, 5] = np.log(self.P / (pw + pa + ps))
        else:
            r[:, 5] = np.log(self.P * Vm / (Vm + va + vs) / pw)
        r[:, 6] = (inn["H"] + vin["H"] - HL - HV) / (self.S * HSTEAM)
        if self.Tc is not None:
            r[-1, 6] = (T[-1] - self.Tc) / 100.0
        return r

    def start(self, k):
        T = tsat(self.P)
        lat = 2.2e6
        n = self.n
        V = np.maximum(self.S - (hliq(T[-1]) - hliq(self.Tf)) / lat, 0.15 * self.S) * np.ones(n)
        L = 1 + self.S - V
        frac = np.logspace(-k, 0, n)
        la, ls = self.fa * frac, self.fs * frac
        x = np.column_stack([T, np.log(L), np.log(la), np.log(ls), np.log(V), np.log(la), np.log(ls)])
        if self.Tc is not None:
            x[-1, 0] = self.Tc
            x[-1, 1] = np.log(0.3 * V[-1])
            x[-1, 4] = np.log(0.7 * V[-1])
        return x

    def solve(self, verbose=False):
        step = [8.0] + [1.0] * 6
        if self.Tc is not None:         # lower the condenser's temperature step by step
            self.E, goal = self.E0, self.Tc
            x = self.start(1.0)
            x[-1, 1], x[-1, 4] = np.log(0.02), x[-2, 4] + np.log(0.8)
            for back in (15.5, 14, 12, 9, 6, 3, 0):
                self.Tc = goal + back / 1.8
                x[-1, 0] = self.Tc
                x, nr = newton(self.F, x, step, itmax=25, verbose=verbose)
            self.Tc = goal
            self.x = x
            return nr
        for k in (1.0, 2.0, 3.0, 0.5):
            for path in ([self.E0], [0.1, 0.2, 0.3, self.E0]):
                x = self.start(k)
                try:
                    for e in path:
                        self.E = e
                        x, nr = newton(self.F, x, step, verbose=verbose)
                        if nr > 1e-8:
                            break
                except (np.linalg.LinAlgError, FloatingPointError):
                    nr = 1.0
                if nr < 1e-8:
                    self.x = x
                    return nr
        self.x = x
        return nr

    def report(self):
        x = self.x
        T, L, la, ls, V, va, vs = self.unpack(x)
        inn, vin, (pa, ps, pw, HL, HV) = self.flows_in(x)
        n, N = self.n, self.N
        rel = lambda a, b: np.abs(a / b - 1).max()
        cl = [rel(inn["w"] + vin["w"], L + V), rel(inn["a"] + vin["a"], la + va), rel(inn["s"] + vin["s"], ls + vs),
              rel((inn["H"] + vin["H"])[:N], (HL + HV)[:N])]
        hout = HL[0] + HV[-1]
        if self.Tc is not None:
            hout += HV[-2] - HL[-1] - HV[-1]      # heat taken by the condenser
        ov = [abs((self.fw + self.S) / (L[0] + V[-1]) - 1), abs(self.fa / (la[0] + va[-1]) - 1),
              abs(self.fs / (ls[0] + vs[-1]) - 1), abs((self.hf_used() + self.S * HSTEAM) / hout - 1)]
        m = L[0] + la[0] * M_A + ls[0] * M_S
        return dict(nh3=la[0] * M_A / m * 1e6, h2s=ls[0] * M_S / m * 1e6, Tb=k2f(T[0]), Tt=k2f(T[N - 1]),
                    S=self.S, Vtop=V[-1], Vtray=V[N - 1], stage=max(cl), overall=max(ov))


if __name__ == "__main__":
    np.seterr(all="ignore")
    print("tower  NH3 ppm    H2S ppm    T bottom F  T top F  steam kg/kg  overhead kg/kg  stage closure  overall closure")
    base = [] if "alt" in sys.argv else TOWERS
    for name in base:
        t = Tower(name)
        nr = t.solve()
        q = t.report()
        print(f"{name:5s} {q['nh3']:10.5g} {q['h2s']:10.5g} {q['Tb']:9.3f} {q['Tt']:9.3f} {q['S']:9.5f} {q['Vtop']:9.5f}"
              f"   {q['stage']:.1e} {q['overall']:.1e}  resid {nr:.1e}")
    if "alt" in sys.argv:
        for label, kw in (("bubble point of the liquid instead of actual vapor", dict(bubble=True)),
                          ("no heat of solution", dict(noheat=True)),
                          ("700 Pa between neighbours", dict(dp_plain=True))):
            print(label)
            for name in TOWERS:
                t = Tower(name, **kw)
                nr = t.solve()
                q = t.report()
                print(f"  {name:5s} {q['nh3']:10.5g} {q['h2s']:10.5g} {q['Tb']:9.3f} {q['Tt']:9.3f} resid {nr:.1e}")
