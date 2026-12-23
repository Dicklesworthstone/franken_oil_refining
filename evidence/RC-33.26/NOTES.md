# RC-33.26: does the twin know how much fuel a refinery's crude heater burns?

No. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `cf915b43a108`. The whole workspace passed there (2,832 tests in 343 runs, none failed). On main it is `d26ca2aec232`, with the same content outside `evidence/` and `.beads/`. It was not run on aarch64.

An EPA contractor measured heater 11H13 of a refinery in Bakersfield on 18 and 19 June 1981 (DeRosier and DaRos, EPA-600/7-84-074b, July 1984, a scan of handwritten sheets). The rule was written on the bead
at 11:18 UTC on 2026-12-23. The first calculation ran at 11:20. The heat fired had to come within 10% on both days.

| Heat fired | 18 June, MW | 19 June, MW | Root mean square miss |
|---|---|---|---|
| Measured: gas by its meter, oil by the carbon in the stack | 12.41 | 11.36 | |
| **The law** | **10.77 (-13.2%)** | 10.85 (-4.5%) | 9.9% |
| The habit, 80% | 10.17 (-18.0%) | 10.33 (-9.0%) | 14.3% |
| The nameplate, in proportion to the crude | 11.55 (-7.0%) | 11.55 (+1.7%) | 5.1% |

| The flue gas | 18 June, measured and by the law | 19 June | Rule |
|---|---|---|---|
| Carbon dioxide in the dry gas, % | 12.1 and 11.75 | 11.7 and 12.02 | Within 1 point. Holds |
| Water in the wet gas, % | 15.90 and 11.58 | 16.46 and 12.43 | Within 2 points. **Fails** |

**So fired heaters stay at level 0.** Before the first calculation I had estimated in my head that the 10% would hold and that the nameplate would do better. The first half was wrong.

| Criterion | State | Where it is shown |
|---|---|---|
| Every figure that is used stands in `figures.tsv` with its page and kind | Met | 77 new figures, each with the number of its image in the scan. No script can find handwriting, so nobody but me has compared them with the page |
| Parts 1 to 7 are reported with both rivals and all variants, whatever they are, misses first | Met | `score_crude_heater.txt`, `test_plant_crude_heater.txt` |
| The atoms and the heat of the combustion balance, and a second calculation without FORL gives the same numbers | Met | `test_plant_crude_heater.txt`: four fuels with known heats. The second calculation agrees within 3 parts in 10^9 where no gas data enter, and within 1.2 in 10^4 where they do: it uses NASA's records, FORL uses FrankenSim's |
| `docs/twin.md` states the outcome, and the level changes only as the rule says | Met | The row of the fired heaters and the section on the crude heater |

## What moves the miss

| One change at a time | 18 June | 19 June |
|---|---|---|
| The crude that takes up the most heat (Basrah Heavy) | -8.4% | -0.1% |
| The crude that takes up the least (Caspian Heavy) | -19.1% | -11.6% |
| Only the crudes that FORL takes, without Helm | -12.5% | -4.5% |
| 4% lost through the walls instead of 2 | -10.8% | -1.9% |
| 1% | -14.3% | -5.7% |
| The refinery's stack thermometer | -12.9% | -3.9% |
| Air at 75 °F | -12.9% | -4.1% |
| Air at 102 °F | -13.5% | -4.8% |
| Shares of oil and gas from part 1 instead of the contractor's | -13.0% | -4.4% |
| The other reading of two digits | -13.1% | -4.5% |
| Measured heat with the oil by its sulfur (12.45 and 11.72 MW) | -13.5% | -7.4% |
| Measured heat with the gas meter as it reads (12.78 and 11.70 MW) | -15.7% | -7.3% |

Day 2 against day 1: measured -8.5%, foretold +0.7%. The gas's heating value by its analysis lies 0.04 and 0.05% above the laboratory's. That check uses NASA's heats of formation in both calculations,
because FrankenSim has no records of propylene and the butanes.

## A crude that FORL refuses

The rule counts every crude of RC-33.20 within 0.02 g/cm³ of this one. On the first day that includes Helm, whose two heaviest cuts have gravities of 1.0447 and 1.0507. `Cuts` ends at 1.044 and refuses it. The
test weighs those cuts itself, from a crude 2% lighter. The model in `src` keeps its limit. On the second day Helm lies just outside the 0.02.

## A fault found by its own test

The first version of `heater::flue` refused a fuel without hydrogen, because FrankenSim refuses a gas that contains nothing. The test burns carbon monoxide and caught it.

## Looked at after the verdict

- To explain the water by the steam that breaks up the oil, the burners would need 1.7 and 1.8 kg of steam for each kilogram of oil. A worked example for another crude heater has 0.35 (Al-Haj Ibrahim and Al-Qassimi 2008).
- The flow of dry gas and its oxygen alone, without any carbon balance, mean 11.90 and 11.61 MW. The law misses those by 9.5 and 6.5%. The rule had named the carbon, so this changes nothing.

## What this does not show

- Which side is wrong. The crude's boiling curve was not measured, the oil had no meter, and the water does not fit either fuel.
- Anything about the firebox. The stack's temperature is an input, so the law cannot say what more tubes or a dirtier tube would do.
- One heater of 1981 on two days is little.
