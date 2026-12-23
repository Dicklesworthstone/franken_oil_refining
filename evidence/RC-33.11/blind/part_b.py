"""Part B: regeneration of a DEA solution."""
import sys
import numpy as np
from common import *
from amine import *

BAR = 1e5
RUNS = {  # wt share, rich H2S, rich CO2, rich C, condenser C, steam kg/kg, bound, E
    1: (0.242, 0.0293, 0.282, 99.7, 47.5, 0.141, 0.0098, 0.30),
    2: (0.357, 0.020, 0.234, 101.6, 47.8, 0.140, 0.0098, 0.30)}
PTOP = 0.9 * BAR + ATM + 4000.0
PREB = PTOP + 30000.0


def latent():
    T = tsat(2.70 * BAR + ATM)[0]
    return hvap(T) - hliq(T), T


def lost_share(verbose=True):
    am = DEA()
    w, s, c, t1, tc, st, bound, _ = RUNS[1]
    T1, T2 = t1 + 273.15, 124.3 + 273.15
    nam = w / am.M
    A = np.array([RHO * w / am.M / 1000])
    qr = speciate(am, np.array([T1]), A, np.array([s]), np.array([c]), bound)["heat"][0]
    ql = speciate(am, np.array([T2]), A, np.array([0.000932]), np.array([0.0127]), bound)["heat"][0]
    steam = st * latent()[0]
    warm = (1 - w) * (hliq(T2) - hliq(T1)) + nam * (amine_sens(am, T2) - amine_sens(am, T1))
    gas = nam * (qr - ql)
    cond = 0.0480 * (hvap(110.4 + 273.15) - hliq(tc + 273.15))
    share = 1 - (warm + gas + cond) / steam
    if verbose:
        print(f"steam {steam:.1f}  warming {warm:.1f}  gas {gas:.1f}  condenser {cond:.1f} J/kg;  lost share {share:.6f}")
    return share


def run(i, lost, **kw):
    w, s, c, t1, tc, st, bound, E = RUNS[i]
    E = kw.pop("E", E)
    r = Regenerator(DEA(), w, s, c, t1 + 273.15, tc + 273.15, st * latent()[0] * (1 - lost), 12, PTOP, PREB, bound, E, **kw)
    nr = r.solve()
    return r, nr


if __name__ == "__main__":
    np.seterr(all="ignore")
    lost = lost_share()
    for i in RUNS:
        r, nr = run(i, lost)
        q, (st, ov) = r.summary(), r.closure()
        print(f"run {i}: lean H2S {q['lean_s']:.5e}  lean CO2 {q['lean_c']:.5e}  reflux {q['reflux']:.5f}"
              f"  T top {q['Ttop']:.3f} C  reboiler {q['Treb']:.3f} C   stage {st:.1e} overall {ov:.1e} resid {nr:.1e}")
    if "alt" in sys.argv:
        print("lost heat 0.12 exactly")
        for i in RUNS:
            r, nr = run(i, 0.12)
            print("  ", i, {k: float(f"{v:.5g}") for k, v in r.summary().items()}, f"{nr:.1e}")
        print("no dilution by condensed steam")
        for i in RUNS:
            r, nr = run(i, lost, dilute=False)
            print("  ", i, {k: float(f"{v:.5g}") for k, v in r.summary().items()}, f"{nr:.1e}")
        print("dissolution heat k for molecular gas only (lost share recomputed)")
        OPT["molecular_heat"] = True
        l2 = lost_share()
        for i in RUNS:
            r, nr = run(i, l2)
            print("  ", i, {k: float(f"{v:.5g}") for k, v in r.summary().items()}, f"{nr:.1e}")
