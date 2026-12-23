"""Steam properties (IAPWS SR1-86(1992)) and a block-tridiagonal Newton solver."""
import numpy as np
from scipy.optimize import brentq

R = 8.314462618
MW = 0.018015
PSI = 6894.757
ATM = 101325.0
LB = 0.45359237
GAL = 3.785411784  # litres


def f2k(f):
    return (f + 459.67) / 1.8


def k2f(k):
    return k * 1.8 - 459.67


TC, PC, RC = 647.096, 22.064e6, 322.0
_a = [-7.85951783, 1.84408259, -11.7866497, 22.6807411, -15.9618719, 1.80122502]
_ea = [1, 1.5, 3, 3.5, 4, 7.5]
_b = [1.99274064, 1.09965342, -0.510839303, -1.75493479, -45.5170352, -6.74694450e5]
_eb = [1 / 3, 2 / 3, 5 / 3, 16 / 3, 43 / 3, 110 / 3]
_c = [-2.03150240, -2.68302940, -5.38626492, -17.2991605, -44.7586581, -63.9201063]
_ec = [2 / 6, 4 / 6, 8 / 6, 18 / 6, 37 / 6, 71 / 6]
_d = [-5.65134998e-8, 2690.66631, 127.287297, -135.003439, 0.981825814]
_ed = [-19, 1, 4.5, 5, 54.5]
_dal = -1135.905627715


def psat(T):
    t = 1 - T / TC
    return PC * np.exp(TC / T * sum(a * t**e for a, e in zip(_a, _ea)))


def dpsat(T):
    t = 1 - T / TC
    p = psat(T)
    return -p / T * (np.log(p / PC) + sum(a * e * t**(e - 1) for a, e in zip(_a, _ea)))


def _alpha(T):
    th = T / TC
    return 1000.0 * (_dal + sum(d * th**e for d, e in zip(_d, _ed)))


def hliq(T):
    t = 1 - T / TC
    rho = RC * (1 + sum(b * t**e for b, e in zip(_b, _eb)))
    return _alpha(T) + T / rho * dpsat(T)


def hvap(T):
    t = 1 - T / TC
    rho = RC * np.exp(sum(c * t**e for c, e in zip(_c, _ec)))
    return _alpha(T) + T / rho * dpsat(T)


def tsat(P):
    P = np.atleast_1d(P)
    return np.array([brentq(lambda T: psat(T) - p, 274.0, 600.0, xtol=1e-12) for p in P])


def newton(F, x0, maxstep, tol=1e-11, itmax=200, verbose=False):
    """F: (N, m) -> (N, m), row j depends on rows j-1, j, j+1 only."""
    x = x0.copy()
    N, m = x.shape
    maxstep = np.asarray(maxstep, float)
    r = F(x)
    nr = np.abs(r).max()
    best = nr
    stall = 0
    for it in range(itmax):
        if nr < tol:
            break
        J = np.zeros((N * m, N * m))
        for v in range(m):
            eps = 1e-6 if v else 1e-5
            for c in range(3):
                xp, xm = x.copy(), x.copy()
                xp[c::3, v] += eps
                xm[c::3, v] -= eps
                d = (F(xp) - F(xm)) / (2 * eps)
                for j in range(c, N, 3):
                    for i in range(max(0, j - 1), min(N, j + 2)):
                        J[i * m:(i + 1) * m, j * m + v] = d[i]
        dx = np.linalg.solve(J, -r.ravel()).reshape(N, m)
        lam = min(1.0, (maxstep / np.maximum(np.abs(dx), 1e-300)).min())
        n2 = np.linalg.norm(r)
        for _ in range(12):
            rt = F(x + lam * dx)
            if np.isfinite(rt).all() and np.linalg.norm(rt) < max(n2 * (1 - 1e-3 * lam), 1e-10):
                break
            lam *= 0.5
        x = x + lam * dx
        r = F(x)
        nr = np.abs(r).max()
        if verbose:
            print(f"   it {it:3d} lam {lam:8.2e} max|r| {nr:9.2e}")
        if nr < 1e-9:
            if nr >= best * 0.5:
                stall += 1
            if stall > 2:
                break
        best = min(best, nr)
    return x, nr


if __name__ == "__main__":
    for T in (273.16, 373.1243, 473.15):
        print(T, psat(T), hliq(T), hvap(T))
    print("reference: 611.657 / 0.6 / 2500.9e3;  101325 / 419.05e3 / 2675.6e3;  1.5549e6 / 852.3e3 / 2792.0e3")
