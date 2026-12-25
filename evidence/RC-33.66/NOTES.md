# RC-33.66: the refinery's heaters burn fuel, and for each barrel they burn far more or less than Detroit's

**Both forecasts fail: level 1.** For each barrel FORL's crude and vacuum heaters burn more than each of six stack tests in Detroit prints, by 94.0 in 100 as a root mean square. Its reformer's four heaters burn less than two pairs of tests print, by 30.1. 15 were allowed in both. Copies of other refineries' heat for a barrel or a tonne are nearer to Detroit in both units. The day files have the fuel, the air, the flue gas and the losses of every heater all the same, with that level beside them.

**The heats were not known when they were foretold**, except those of the reformer's stacks in August 2020, which judge nothing. The rule and the forecast were each stamped by two outside authorities before a heat input of a judged test was opened.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `fdae08155f1a691c2e55ef47aaa4ad0715c86387`. The whole workspace passed on the same host on the same commit (3,390 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 5 are carried out as written, in the order of design 6, and a failure is reported as a failure | Met. 1 and 2 fail, 3 goes to the copies, 4 and 5 hold | `test_heaters_per_barrel.txt`, `judged.md`, `log.jsonl`, the stamps beside `rule.md` and `forecast.md` |
| Every document says which of Detroit's heats were known before | Met | `rule.md`, `judged.md`, `docs/twin.md`, "What the heaters burn for each barrel, held against Detroit" |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its report and page | Met. Two are invented: 2 in 100 through the walls, and air of 20 °C | `labels.txt`, `check_figures.txt` |
| The day file has fuel, flue gas and losses for the crude heater, the vacuum heater and the reformer's four heaters, and no older statement is left standing that the refinery's heaters burn nothing | Met | `fires.txt`, `day_log.jsonl`, `docs/twin.md` sections 3 and 6 |

## The judgments

| | FORL | Allowed or rival | |
|---|---|---|---|
| 1. Crude and vacuum heater, six tests | 94.0 in 100 | 15 | fails |
| 2. Reformer, two pairs of tests | 30.1 in 100 | 15 | fails |
| 3. Crude unit against copies | 94.0 | Tosco 93.6, Trecate 150.9 | Tosco's is nearer by a hair |
| 3. Reformer against copies | 30.1 | Trecate's 13.3 and 7.1 | both are nearer |
| 4. Second calculation, 57 numbers | 0.0668 in 100 | 0.1 | holds |
| 5. Books | 2.2e−16 | 1 in 10^9 | holds |

The faults that are planted in `log.jsonl` show that the checks find a heat that is wrong by 2 in 1000, a day whose crude heater gives 10 in 100 more, and a stack that loses 1 in 1000 more than its flue gas carries.

## What the day file says now

In the first hour the six heaters burn 475.6 GJ, which is 132 MW, and send 24.6 t of carbon dioxide up their stacks. The reformer's outlet gives its feed 100.3 GJ, so the heater before the first bed gives 23.3 GJ where it gave 123.7 to a feed that came cold.

## What this does not show

- **That FORL's heaters are wrong by those numbers everywhere.** Detroit is one refinery. Its crude, the temperature before its heater and its reformer's recycle gas are not printed. FORL's own stand in for them.
- **Where the crude unit's miss comes from.** FORL's crude reaches its heater at 240 °C, and the three real trains of RC-33.63 print 191, 224 and 253 °C, so the train alone does not explain it. A bead of its own has to find out.
- **That the refinery makes enough gas for its fires.** Its own fuel gas is not led to them. What burns is Detroit's gas of June 2022.
- **How large a heater or the exchanger is,** how many burners it has, and what nitrogen oxides it makes.
- **The coker's and the hydrotreater's heaters.** Their feeds come cold in FORL, so they burn nothing yet and are only told beside Detroit's.
