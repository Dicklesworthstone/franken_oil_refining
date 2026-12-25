# RC-33.68: FORL's refinery gets its gas plant

**The gas of FORL's cracker and coker no longer leaves the refinery as it came.** A drum and four towers part it, with the cracked gasoline, into dry gas, LPG and gasoline. The day file holds every stage of the four towers.

**Level 1, as before.** The towers are those of a plant in China that FORL's forecast missed by 24 K (RC-33.67), and the oils boil like a third plant's. No real plant judges what stands here.

**Two of six stamped judgments failed on their first run,** the balance over the stages and the second calculation. Both causes were found and mended before anything was pushed. `first_results.txt` holds what the first runs said.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `d029c735d40d2a64b5af7134a9965a49ba21f07a`. The whole workspace passed on the same host on `afc241c1`, which has the same code of this bead (3,446 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 6 are carried out as written, and a failure is reported as a failure | Met. All six hold now, 2 and 3 failed at first | `judged.md`, `first_results.txt`, `test_gas_plant_unit.txt`, `state.txt`, `day_before_and_after.txt`, `time.txt` |
| Every document says that the unit's settings are another plant's, that its oils boil like a third plant's, and that nothing in this bead raises its level | Met | `docs/twin.md`, "The gas plant behind FORL's own cracker and coker"; `examples/gas_plant/mod.rs`; the head of `examples/crude_state.rs` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met. No number was invented for it | `labels.txt`, `check_figures.txt`, `test_plant_figures.txt` |
| No document still says that FORL's refinery has no gas plant, and the products that it no longer sells are gone from every list | Met | `docs/twin.md`, `refinery.txt` |

## The judgments

| | First run | Now | Allowed |
|---|---|---|---|
| 1. The refinery's books | To the count, 0 J | To the count, 0 J | To the count, 0 J |
| 2. Second calculation, temperatures | 0.0633 K | 5.4e-07 K | 0.01 K |
| 2. Flows, substances, heats | 4.7e-05 | 1.7e-07 | 1e-4 |
| 3. Stages, drum and coolers | 5.3e-09 | 4.3e-12 | 1e-9 |
| 4. The four limits | Within 1e-6 | Within 1e-6 | 1e-6 |
| 5. The older day's 174,216 numbers | None moved | None moved | None |
| 6. Time for the 24 hours | Not measured | 1.04 times | 1.25 times |

`log.jsonl` shows that the checks find one temperature that is wrong by 0.01 K in the second calculation's table, a thousandth of the hydrogen gone from one stream inside the plant, and an LPG that leaves warmer than its condenser.

The time was measured with programs that the trial before this commit had built, on a host that others were using. `time.txt` has the load beside each run.

## What this does not show

- **That a real gas plant behind this cracker would make these products.** The towers fit another cracker's gas. ENAP's refinery at Bío Bío could judge the towers: a thesis shows what its gas plant takes in and loses on an operating day (`farina-udec`). They were opened at 07:05 UTC, after this bead's judgments stood, and RC-33.69 judges FORL's towers with them. The rule was wrong to say that no such source was known.
- **What the oils boil like.** FORL's cracker gives their elements and their weight only.
- **What the main fractionator does.** It is not calculated. The wash oil is taken to come back clean, and the plant's heat holds what that costs.
- **The compressor's work.** It is part of one number with its coolers and the drum.
- **Water, amine units, sizes and trays.** The dry gas and the LPG keep their hydrogen sulfide.
- **What the heat laws are worth above 616 K.** No measured critical point of a pure hydrocarbon that boils higher was compared.
