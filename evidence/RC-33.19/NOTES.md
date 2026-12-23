# RC-33.19: does a flash at equilibrium foretell a vacuum tower's gas oil?

No. Measured on 2026-12-23 on native aarch64 macOS, on a clean clone of commit `6239a821d4d3614ebdb3b54a3f95dd0682a43d64`. The whole workspace passed there
(2,781 tests, 0 failed) with eight `xtask` lints at exit 0. On `main` the same change is commit `21b8fd96fd15cf4daa9e601b3945e2221f29567e`. The two differ only in what RC-11.1's close
added: its evidence, the tracker files and a few lines of `docs/delivery/bridge_plan.md`. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. Nothing was run on x86-64.

The plant is the vacuum tower of Luján de Cuyo, which Hanson and Martin printed before and after its rebuild of 2000. The rule was written on the bead at 06:46 UTC on 2026-12-23, before anything was
calculated. Nothing is fitted. The unit gets level 3 only if both parts hold.

| Part | Foretold | Plant | Rivals | Holds |
|---|---|---|---|---|
| 1. After the rebuild, 720 °F and 15 mmHg with the printed steam: gas oil in vol% of the crude | 42.4 | 31 | "As before the rebuild" 25, a boiling point without a mixture 29.8 | **No.** It misses by 11.4. Less than 3 and less than 1.2 were asked |
| 2. Before the rebuild, 28 mmHg without steam: the flash zone's temperature for the plant's 25% | 691.0 °F | Not printed. 690 to 750 °F follow from the furnace's limit and the fall behind it | - | Yes, by one degree |

The variants that the rule asks for:

| | Part 1 | Part 2 |
|---|---|---|
| Watson's factor 11.8 | 42.3 | 691.1 °F |
| Watson's factor 12.2 | 42.5 | 690.9 °F |
| Lightest oil of the feed as steep as from 788 to 824 °F | 42.8 | **688.0 °F, outside the range** |

These numbers are for cuts of 15 K. With 5 K (the second calculation's `--score`) they are 42.38 and 691.1 °F. So the unit stands at level 2: an independent solver returns the same flash and the same tower, and the plant's yield is missed.

| Criterion | State | Where it is shown |
|---|---|---|
| Every figure of the tower stands in `figures.tsv` with its kind and picture, and the rejected sources with their reasons in `sources_rejected.tsv` | Met | 21 rows of the tower, 11 of them read from pictures by eye, and 4 for Goossens' law. 12 new rows of sources that were read or tried and not used. `check_figures.txt`: 68 of 68 sources, 1,386 figures, no failure |
| Parts 1 and 2 are reported with the rivals and the variants beside them, whatever they say | Met | The tables above. `test_plant_vacuum_tower.txt`, `rc_33_vacuum_tower/.../log.jsonl` |
| The mass of every cut and the heat close on every stage, also with the residue of RC-33.14's crude tower as feed | Met | At most 1 part in 10^15 of the feed and 1 in 10^14 of its heat, in three towers. The third has that residue, 326 t/h, as its feed |
| A second calculation without FORL gives the same flash and tower within 1 part in 1,000 of every flow and 0.1 K | Met | 78 numbers: 5e-7 K and 2e-6 of a flow or yield apart |
| `docs/twin.md` states the outcome and the level that follows from the rule | Met | Section 3, level 2 |

## What has to be said about the work itself

- **The rule's own shortcut made more than half of the miss.** It took over the crude tower's single cut for all oil above 600 °C, a sixth of this crude. In a vacuum tower much of that cut goes up. With cuts
  up to 680 °C the flash gives 35.5 instead of 42.4. That was chosen after the first result was seen, so it cannot count. It fails as well.
- **The tower above the flash zone rests on assumptions**, because the paper prints neither draw temperatures nor heats: ten stages, the two draws, a top at 60 °C, a heavy pumparound cooled by 120 K, and its heat.
  The first choice for that heat, all of what a tower of 1992 took out for each pound of gas oil, has no steady state here. 0.7 of it was taken after that was seen. It gives both pumparounds the share of the heat that they had there. The
  temperatures of the draws move by at most 7 °F when these are varied. They are reported and judge nothing.
- The Watson factor changes the cuts' gravity and mass. The small correction that the vapor pressure would need for factors other than 12 is left out.
- The paper does not say whether its 70,000 barrels a day are crude or the tower's feed. The tests take crude. The yields do not depend on it.
- The crude tower's test refused a feed on the last tray. That is a legal tower now, so the test asks for a tray below the last. Its results did not change, and both state files keep their digests.

## Seen after the rule had failed

With the plant's yields the tower needs an overflash: 11% of the feed falls back into the flash zone. The flash counts most of that as gas oil. A tower of 1992 recycled 12% of its feed as slop. This would explain what the
finer cuts leave, and nothing here proves it.

## What this does not show

- That an equilibrium flash fails everywhere, or why it fails here. It is one tower in two states.
- Anything about the draws' temperatures, the pumparounds or the quality of the gas oils.
- Droplets carried upwards, cracking, the furnace or the ejectors.
- A run on x86-64.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
