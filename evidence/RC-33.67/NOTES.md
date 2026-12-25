# RC-33.67: a whole gas plant, whose forecast misses a plant in China on temperatures and holds on products

**The forecast fails on temperatures: level 1.** Eight temperatures miss by 24.03 K as a root mean square, where 5 were allowed and a rival without any column misses by 14.15. Four products come within 1.50 t/h of 153.7, where 3.074 were allowed and a sharp cut misses by 1.92.

**One solver now runs every column of this kind.** It gives the numbers of the older one on the four columns that were judged before, and the older one is gone.

The rule and the forecast were each stamped by two outside authorities before the plant's temperatures and products were opened. The analysis of the gas, which is an input, had been seen before the rule.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `e20f85c8123773353d3dd0c7efede2425a8f13e7`. The whole workspace passed on the same host on the same commit (3,421 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 6 are carried out as written, in the order of design 8, and a failure is reported as a failure | Met. 1 and 2 fail, 3, 4, 5 and 6 hold | `test_gas_plant.txt`, `test_light_column*.txt`, `judged.md`, `log.jsonl`, the stamps beside `rule.md` and `forecast.md` |
| Every document says what was seen before the rule was stamped, and that the plant's values are industrial by the authors' word | Met | `rule.md`, `judged.md`, `docs/twin.md`, "A whole gas plant, held against a refinery in China" |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met. No number was invented for it. The solver's step sizes are labelled as such | `labels.txt`, `check_figures.txt`, `test_gases.txt` |
| The older column's solver is gone from the library and from its reference script, and no document still describes it as the present one | Met. Its last rows are kept as a fixture, `light_column_rows.tsv` | `test_light_column*.txt`, `docs/twin.md` section 7, `crates/forl-flowsheet/CONTRACT.md` |

## The judgments

| | FORL | Allowed or rival | |
|---|---|---|---|
| 1. Eight temperatures | 24.03 K | 5 | fails |
| 2. Against a rival without a column | 24.03 K | 14.15 | fails |
| 3. Four products | 1.50 t/h | 3.074, sharp cut 1.92 | holds |
| 4. The older column's numbers | 5.0e-9 K, 5.0e-11 | 1e-6 K, 1e-8 | holds |
| 5. Second calculation | 4.6e-7 K, 6.4e-7 | 0.01 K, 1e-4 | holds |
| 6. Books | 9.4e-10, 5.2e-10 | 1e-8, 1e-9 | holds |

`log.jsonl` shows that the checks find a temperature that is wrong by 0.02 K in the test's output, one that is wrong by 0.01 K in the second calculation's table, and one wrong figure and one wrong coefficient beside their sources.

## What this does not show

- **That FORL's columns are wrong by 24 K.** 9.41 K are left without the desorber's bottom, for which the paper prints 56.3 °C in one table and 120.49 in another. The paper names no instrument for the first, and the second is from a simulation.
- **That they are right.** The paper calls its values industrial and says nothing about instruments or the day. FORL is too warm at all eight places, and why is open.
- **How it does with water,** a compressor, or an amine unit. None of them is in here.
- **What size the towers have,** whether a tray floods, and how far a real tray falls short of equilibrium. Every stage here is an ideal one.
- **Anything about FORL's own refinery.** Its cracked gas and its coker's gas still leave as they come. RC-33.68 is to put the gas plant behind them.
