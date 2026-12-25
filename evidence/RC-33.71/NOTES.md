# RC-33.71: who burns too much

**The forecast fails its limit: FORL misses four units by 30.5 in 100 where 25 were allowed.** It is nearer than a copy of Detroit (48.8) and, by less than one in 100, than a copy of Taranto (31.3). For crude it is Detroit that stands alone. The judge is a design house's own database and no measurement, so no level moves.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `0b51b95ecd89f27440e018554ae842872c572706`. The whole workspace passed on the same host on the same commit (3,534 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 4 are carried out as written, in the order of design 5, and a failure is reported as a failure | Met. The first fails | `judged.md`; `rule.md` and `forecast.md` with their stamps; `opened.txt`; `test_heaters_design_house.txt`; `house_log.jsonl` |
| Every document says that the judge is a design house's database and no measurement, and that no level rose by it | Met | `docs/twin.md` (the row "Heaters, heat for each barrel" and its section), `CHANGELOG.md` section 59, `docs/delivery/bridge_plan.md` |
| The repository holds five numbers of the report with their page, and no table and no drawing of it | Met | `tests/fixtures/plant/figures.tsv`, case `heaters/recap`, page 30 |
| What stays covered of the report is named | Met | `docs/twin.md`, `judged.md` |

## The judgments

| | Found | Allowed |
|---|---|---|
| 1. Root mean square of FORL's misses | 30.5 in 100 over four units | 25 |
| 2. The same for the copies | Detroit 48.8, Taranto 31.3 | FORL's smaller than both |
| 3. Crude and vacuum units for a tonne of crude | report 0.1665, FORL 0.1318, Detroit 0.0703 Gcal | the farther one is named: Detroit |
| 4. Second calculation | 6.1e-8 of a number | 1e-4 |

The coker's cell prints 0.000, so the rule leaves it out. `house_log.jsonl` shows that the script comes to the same words from the printed lines, and that it finds a figure that is 10 in 100 too large and a table that is wrong by 1 in 10^5.

## The order in which things happened

The rule was stamped at 09:46:20 UTC, the forecast at 09:53:00, and the cells were opened at 09:53:09 on 25 December 2026. `opened.txt` lists what the program showed: five cells and nothing else.

## What this does not show

- **That FORL's crude unit is right.** The design house burns more than FORL and FORL more than Detroit. One more voice does not settle who is right.
- **Why FORL is below the design house in every unit.** A design house counts all that stands at its unit's fence. The report says so of the gas plant beside its crude unit, and does not say it for the others.
- **Anything about the coker or the cracker.**
- **That FORL is better than Taranto's fuel of 2005.** The margin is less than one in 100.
- **A real refinery.** The four reference refineries of the report are planning models and no plants.
