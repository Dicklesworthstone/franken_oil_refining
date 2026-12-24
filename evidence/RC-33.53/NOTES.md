# RC-33.53: a small refinery's vacuum tower, foretold from its feed

**The forecast fails.** FORL's vacuum tower was given the feed, the temperatures, the pressures and the steam of a real unit ([Osipov and others 2021](https://www.mdpi.com/2227-9717/9/11/1865)), and its products were foretold before they were read. The gas oil misses by 13.54 and 6.53 vol% of the feed where 5 were allowed, and the tar's distillation by 23.7 K where 15 were. A flash without trays misses by more than twice as much. The vacuum column stays at level 2 in `docs/twin.md`.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `f5cc38f588f5bf20d3086022f6fceb5902210d84`. The whole workspace passed on the same host on `576dda5`, which has the same code of this bead (3,134 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any flow, temperature, pressure or density of the unit was read, and the text says what had been seen | Met: 09:09:48 UTC. The inputs were opened at 09:11:13 | The bead's description |
| The forecast stands on the bead with a time before the gas oil's flow and the tar's analysis were read | Met: posted at 09:25:07 UTC, answers opened at 09:25:12 | The bead's comments; `small_vacuum_forecast.tsv` |
| Judgments 1 to 4 are carried out as written, with both rivals, and a failure is reported as a failure | Met. 1, 2 and 3 fail, 4 holds | `test_small_vacuum.txt` |
| A second calculation that shares no code with FORL agrees within the limits | Met: 50 numbers, at most 0.033 of what is allowed | `log.jsonl`, `second.txt` |
| The conversion of D1160 gives the example of Riazi's table 3.13, and points that do not rise are refused | Met | `test_d1160.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say how far the vacuum tower may be trusted and what follows for one behind Leona's residue | Met | `docs/twin.md`, "A second vacuum tower, foretold from its feed"; `crates/forl-assay/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Plant | Forecast | Allowed | |
|---|---|---|---|---|
| Gas oil, tar for bitumen, vol% of the feed | 44.80 | 58.34 | 5 | fails |
| Gas oil, tar for sale, vol% of the feed | 54.91 | 48.38 | 5 | fails |
| Tar, D1160 at 6, 12, 23, 34 vol%, °C | 460, 478, 506, 525 | 494.2, 503.2, 522.4, 538.2 | 15 K, root mean square | fails |
| Tar, kg/m³ | 989.4 | 1002.4 | 10 | fails |
| Gas oil, root mean square miss of both ways, vol% | | 10.63 | below the rivals' 25.22 and 35.95 | holds |

The plant drew more gas oil the second time, the forecast has less. So the order is wrong as well.

## What was changed or found after the rule was written

- **The pressure at the bottom, a mistake of mine.** After the inputs were opened, a comment on the bead called this a gap of the rule and took the authors' pressure on the tar for both ways of running. The rule had no gap there: above 200 mm Hg it asks for their pressure on the feed. This was corrected on the bead at 09:18:23 UTC, before any calculated number was read, and the rule was followed as written. With the tar's pressure the second forecast would have been 45.19 in place of 48.38, a larger miss.
- **At which pressure the D1160 temperatures count.** The rule only said what holds above 400 °C, and they end at 360. They were read as at one atmosphere, because the feed flashes at 119 °C. Posted before any calculation.
- **An efficiency of 1 and an overflash of 0,** which the rule wanted told, have no solution. With perfect trays nothing condenses at a top that is as warm as tray 1, and without overflash a tray runs dry. 0.97 and 0.05 vol% were told in their place. They come from the second calculation and are not in the test.
- **The tar's flash point,** 288 °C, had been seen before the rule was written. The rule says so. It is not judged.
- **The second calculation first used another limit** in the fit of the law above 32 vol% and got a curve 4 K off. It was set to the library's limit, which dates from RC-33.52, before the forecast was posted.
- **Where the tar's distillation begins.** The conversion to D1160 needs that temperature, and neither the rule nor the posted forecast named it. The test takes it at 1 vol%. With any start between 0.05 and 4 vol% the miss lies between 22.3 and 23.9 K. Calculated and posted after the answers were known.
- **The conversion weighs a lot.** The residue's true boiling points, held directly against the plant's D1160 temperatures, would miss by 13.6 K and so lie within the limit. That is not a fair comparison, because the plant printed D1160. Found after the answers were known.

## What this does not show

- **Which part is to blame.** Two thirds of the feed's boiling curve are the law of RC-33.52 and no measurement. The tar points to a heavier end than the law gives. But no curve that was tried brings both ways of running or the tar's light end within the limits.
- **That the plant's numbers fit together.** The paper prints one analysis of the feed for two ways of running, one of them averaged from log sheets, and no measured flow of the tar or of the oil at the top. FORL's feed gives off almost the same vapor both times, while the plant's gas oil alone differs by 10 vol%.
- **At which temperature the plant's cubic metres count.** They were taken as cold.
- **How well trays, wash or stripping are described.** They move the gas oil by less than the unmeasured end of the curve does.
