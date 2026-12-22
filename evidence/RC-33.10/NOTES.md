# RC-33.10: reformer tubes and a hydrotreater bed, computed and compared with working plants

Commit `9678dc9`, native aarch64 macOS, on a clean clone with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. On the same clone the whole
workspace passed (2,615 tests) and eight `xtask` lints exited 0. The tests were not run on x86-64:
every `rch` worker was full on 2026-12-22.

| Criterion | Where it is shown |
|---|---|
| The heat that the tubes can take up is compared with the plant's, every correlation named and in range | `test_plant_furnace.txt`. "without_the_rate_law_the_tubes_take_up_a_sixth_more" uses only correlations inside their printed ranges: 96.3 MW where the plant's gas took up 82.4. "the_tubes_take_up_a_seventh_more_heat_than_the_plants_did" adds the published rate law, which is used above the temperatures and pressures it was measured at, and says so: 94.1 MW. "a_tube_outside_a_correlation_is_refused" plants a case outside each range |
| `xtask lint deps` and `check-deps` pass with each new link on both architectures | No new link was needed. The gas data and transport properties come from `fs-thermochem`, which was linked before. Both lints pass, and `check-deps` resolves the closure for x86-64 Linux, aarch64 Linux and aarch64 macOS (`xtask_lint_deps.txt`, `xtask_check-deps.txt`) |

`fs-porous` was read and not linked: its reacting beds are for slow cooking-type bodies with their own rate laws, and neither unit
here can use it. The furnace tube takes its film and pressure drop from printed correlations instead, and SciPy solves the same tube
from NASA's data without FORL.

## The furnace against the Petrokemija ammonia plant

Nothing is fitted.

| | Computed | Plant |
|---|---|---|
| Heat taken up, MW | 94.1 | 82.4 |
| Gas leaving the tubes, °C | 824 | 800 |
| Methane left, mol% dry | 6.6 | 10.3 |
| Pressure drop, bar | 1.33 | 1.58 |
| Fall of the outlet when the walls cool from 850 to 830 °C, K | 19.6 | 19.5 |

## The bed against the Bandar Abbas diesel hydrotreater

The order and activation energy come from a published pilot study. The rate is set on one run of the refinery.

| Change | Sulfur left, model | Sulfur left, plant |
|---|---|---|
| 340 to 334 °C at the inlet | 1.35 times | 1.28 to 1.41 times |
| Space velocity 2.34 to 2.10 per hour | 0.81 times | 0.67 to 0.82 times |

What this does not show:

- That the tubes are right in absolute terms. They take up a seventh more heat than the plant's did and the gas leaves 24 K too hot.
  The metal's conductivity and the shape of the wall temperature move the outlet by 10 to 19 K, and the paper prints neither.
- The rate of any hydrotreating catalyst. The pilot's own rate would leave 45 ppm of sulfur where the refinery left about 1,870.
- The gas rate and the pressure in the bed. The law does not contain them. In the plant a seventh less gas left 27 to 44% more sulfur,
  and 18% more pressure left 7 to 13% less.
- The plant networks. They still use the older cards; RC-33.12 connects them.

In the records, the build folder is written as `$CARGO_TARGET_DIR`. Nothing else was changed.
