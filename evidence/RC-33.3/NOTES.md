# RC-33.3: the hydrotreater and the amine units against their plants

Commit `81586f6`, native aarch64 macOS, on a clean clone with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. On the same clone the whole
workspace passed (2,526 tests) and eight `xtask` lints exited 0. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| The prediction for days 47 to 50 beside the plant, with and without ageing | `test_plant_hydrotreater.txt`, "outlet sulfur on days 47 to 50". Eight fits, set on days 1 to 4 or 2 to 4, with two rate laws. None beats "as on days 1 to 4". The first days show no ageing, so a fit that allows it returns zero |
| The absorber's treated gas and rich loading beside the measured values | `test_plant_amine.txt`, "Signalta's treated gas". Set on one of three tests, the other two come out with H2S wrong by a factor of 1.6 and CO2 by 0.09 mol%. Rich less lean loading, on the two tests whose acid gas was metered: 2.0% for H2S and 8.3% for CO2 |
| Design and simulated figures are never counted as measurements | The test prints the 2021 regenerator's data sheet and its authors' simulation, and asserts only that the sheet closes for hydrogen sulfide within its digits. `test_plant_figures.txt` checks that every figure carries its kind |

Also shown: St1's regenerator, set on one of five runs, predicts the other four within a factor of 1.6 for H2S, 1.2 for CO2 and 1.2
for reflux. The hydrotreater's law, fitted on 17 of 18 pilot runs, misses the one left out by a factor of 1.4. The equilibrium
law agrees with SciPy within 1e-6 and with a calorimeter within 4 kJ/mol. `test_water.txt` compares the steam with the values IAPWS
prints. `scripts/plant/check_figures.py` found all 480 figures and 338 laboratory points in the 27 sources on 2026-12-22, and
`scripts/plant/amine_reference.py --check` reproduced its file.

In the records, the build folder is written as `$CARGO_TARGET_DIR`. Nothing else was changed.

What this does not show:

- A rate law for a refinery hydrotreater. Petromidia's operators held the product at one sulfur, and such days cannot test one. The
  unit stays at level 2 in `docs/twin.md`.
- Anything about the South Pars absorber, which the work item named first. Its solvent takes up half a mole of carbon dioxide per mole
  of hydrogen sulfide, its gas loses nearly a whole one, and no pressure is printed. The Signalta plant took its place.
- The plant networks. They still use the older amine cards, whose equilibrium line and steam demand the caller supplies.
