"""A few sensitivities quoted in result.md."""
import numpy as np
import part_a
from part_a import Tower
from amine import DEA, speciate, RHO
from common import *
from part_b import RUNS, PTOP
np.seterr(all="ignore")


def show(tag, t):
    nr = t.solve()
    q = t.report()
    print(f"{tag:34s} NH3 {q['nh3']:.5g} H2S {q['h2s']:.5g} T {q['Tb']:.2f} {q['Tt']:.2f} resid {nr:.0e}", flush=True)


for f in (0.99, 1.01):
    t = Tower("63"); t.S *= f; show(f"63, steam x {f}", t)
for f in (0.98, 1.02):
    t = Tower("47"); t.E0 *= f; show(f"47, E x {f}", t)
lnk25 = part_a.lnk(3, 1.8 * 298.15)
print("pK of NH4+ at 25 C and 100 C from the table:", lnk25 / np.log(10), part_a.lnk(3, 1.8 * 373.15) / np.log(10))
part_a.KC[3, 0] -= 0.475 * np.log(10)
for n in ("9", "54A"):
    show(f"{n}, NH4+ pK lowered by 0.475", Tower(n))
for i in RUNS:
    w, s, c, t1 = RUNS[i][:4]
    o = np.ones(1)
    T = (t1 + 273.15) * o
    q = speciate(DEA(), T, RHO * w / 0.10514 / 1000 * o, s * o, c * o, 0.0098)
    nw, na = (1 - w) / MW, w / 0.10514
    pw = psat(T) * nw / (nw + na)
    print(f"DEA run {i}: over the rich solution as it enters: H2S {q['ps'][0]/1e3:.1f}, CO2 {q['pc'][0]/1e3:.1f}, water {pw[0]/1e3:.1f} kPa; top stage {PTOP/1e3:.1f}")
