# RC-33.34: a cooling tower whose cold water follows from the weather

The forecast holds. Two numbers of a tower's fill were fitted to sixteen points of a pilot tower in Almería. A forecast for the other campaigns, posted on the bead before the answers were read, misses the cold water of 114 points by 0.652 K (root mean square), where the rule allows 1.0 K. The best of four simpler rules, fitted to the same sixteen points, misses by 1.946 K, and a constant approach, which FORL had asked of its caller until now, by 8.906 K. The consumed water is 5.8% too little in sum and passes by a small margin.

By this bead's rule the tower came to level 3. It stayed there only until the next bead: RC-33.35 tried the same two numbers on a later campaign of the same tower, where the forecast failed, and lowered it to 2.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2fdaeec357c88e94d2e6e3a970e0d12b6a106785`, which holds RC-33.35 as well. The whole workspace passed on commit `49cabdea8d1770c955fdff75299ca0c0af73eb7a` (2,890 tests, 0 failed), which differs from it only in documents, evidence and beads. It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast's digest stands on the bead before the answers were read | Met: posted at 18:39:43 UTC, read at 18:39:54 UTC on 2026-12-23. SHA-256 `571065123b71d6413e3af3550699be81c1561e5edd53a314549754f00c240440` | The bead's comments. `digest.txt`: the file in the repository still has it |
| Every value is found in the source's own files, with source, licence and attribution | Met: 1,155 numbers, bit for bit | `check_figures.txt`, `tests/fixtures/plant/sources.tsv` |
| The judged number stands beside all four rivals and every variant, and the consumed water too | Met | `test_cooling_tower.txt`, `score.txt`, the section "The cold water of a cooling tower" in `docs/twin.md` |
| Water, dry air and heat balance in every point, every refusal has a test, and a second calculation gives the same numbers | Met: 188 points and 310 numbers, those of RC-33.35 among them, agree within 0.005 K or 0.1 l/h | `test_cooling_tower.txt`, `e2e_rc_33_cooling_tower.txt`, `log.jsonl` |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met: 0.652 K, level 3 by this rule. The document says 2 now, because of RC-33.35 | `docs/twin.md` |

## Changed against the first plan

The rule was changed openly on the bead at 18:30 UTC, before any calculation. The file of the first campaign holds the seventeen points of the third campaign too, number for number, and the file of the second holds one of them. So the third campaign was no longer unseen. Only sixteen points serve the fit, only 114 are judged, and the seventeen are reported beside them.

## Numbers

| Miss at the 114 points | Cold water, K |
|---|---|
| The tower | 0.652 |
| Power of the flow ratio | 1.946 |
| Straight line | 5.537 |
| Constant share of the distance to the wet bulb | 6.581 |
| Constant approach | 8.906 |
| Variants: two exponents, Lewis factor one, sea level, Merkel, fan in percent | 0.622, 0.653, 0.655, 0.657, 2.297 |

| Consumed water | Sum | Root mean square |
|---|---|---|
| The tower, 114 points | -5.8% | 12.5% |
| All heat evaporates water, 114 points | +5.0% | 16.1% |
| The tower, the 17 points known before | -9.7% | 11.5% |
| All heat evaporates water, the same 17 | +3.3% | 6.1% |

## Found on the way

- **The dataset contradicts itself about its licence.** Record page and README: CC BY 4.0. The archive's `LICENSE.md`: the text of CC BY-SA 4.0. It is used under CC BY 4.0 with attribution. Whoever passes the table on under other terms should ask the authors.
- **The README gives the fan's speed in percent for the air curve.** In percent the curve does not fit the sixteen points (2.71 K), in hertz it does (0.25 K).
- **A fault in FORL's first version, found by a test.** At one point the air is exactly as warm as the water. The check that air never gets warmer than what came then failed by rounding. It has a thousandth of a kelvin of room now.

## What this does not show

- **Any other tower.** The fill's two numbers belong to this pilot. No refinery tower with measured points was found.
- **The whole range equally well.** Below 8 m³/h the forecast is 1.1 K too cold on average, from 8 to 16 m³/h 0.7 K too warm.
- **What the meter counts.** One point consumed about twice the water that its heat can evaporate.
- **Drift, blowdown, wind, ice, rain below the fill, and the fan's work.** They are not in the model.
- **A better model than the authors' own.** Their abstract gives smaller misses, for points that it does not name.
