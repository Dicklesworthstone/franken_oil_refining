# RC-33.24: is the sulfur of a real vacuum gas oil foretold from the day's crude blend?

No. Measured on 2026-12-23 on x86-64 Linux, on a clean clone of commit `2d5e0a97c532`. The whole workspace passed there (2,821 tests in 341 runs, none failed). This commit was not run on aarch64.

The refinery in Burgas ran eleven crudes and an imported residue within 76 days and measured the sulfur of its hydrotreater's gas oil on 24 of them, from 1.19 to 2.82 wt% (Stratiev et al., Resources 2024, 13,
86, CC BY 4.0). The rule was written on the bead at 09:08 UTC on 2026-12-23, before a measured value was read. The first calculation ran at 09:10 UTC.

| Typical miss over the 23 days that have a measurement before them | wt% sulfur | Rule |
|---|---|---|
| Part 1: blended from each crude's laboratory cuts | 0.189 | At most 0.157 and below both rivals. **It isn't** |
| Part 2: blended from each crude's own sulfur, spread as in a typical crude | 0.188 | Below the ratio. **It isn't** |
| Copy of the last measurement | 0.191 | |
| Sulfur of the whole blend times the first day's ratio | **0.160** | |

**Neither part holds, so no unit of the twin gets its feed from a crude blend yet.**

| Criterion | State | Where it is shown |
|---|---|---|
| The blend, the cuts and the 24 measurements stand in tables, a script finds the printed numbers in the documents and reads both drawings again | Met | `check_figures.txt`: 580 numbers of the blend's crudes, no failure. `read_blend.txt`: 535 bars and 24 marks |
| Parts 1 to 6 are reported with both rivals and all variants, whatever they are, misses first | Met | `score_crude_blend.txt` |
| A second calculation gives the same foretold sulfurs | Met | `test_plant_crude_blend.txt`, `e2e_rc_33_crude_blend.txt`. Rust and Python agree within 0.000002 wt% on all 76 days |
| `docs/twin.md` states the outcome as the rule says, and the rejected table is named with the reason | Met | The section on the crude blend, and the last row of `sources_rejected.tsv` |

## What else was found

- **The forecast is too high,** by 0.12 wt% on average, and by 0.2 to 0.4 while the crude turned sour from day 48 to 57. The authors' own calculation misses by 0.174.
- **Laboratory cuts gain nothing** over the crude's total sulfur. For single feeds the two ways differ by up to 0.76 wt% (the residue), in the blend of the 24 days by at most 0.11.
- **Three of the seventeen variants would have met the rule:** the residue left out (0.155), and the mean blend of five or seven days (0.151 and 0.154). They were chosen after the result was known, so they
  change nothing.

## How the drawings were read

- **Blend, figure 1:** the bars are line art. The largest share of each feed agrees with the printed table 2 within 0.056 points, and the crudes of each day add up to 99.86 to 100.03%.
- **Measurements, figure S4:** the marks carry no day. The authors' calculated value beside each one does: the same sum over their tables 1 and 11 meets the first 19 marks within 0.0026 wt% on days that keep a
  steady rhythm of three samples a week. The last five lie between the sums without and with the residue. No measured value was used for this.

## Choices the rule did not spell out

- The residue has no sulfur printed below 380 °C, so its cut from 360 to 380 °C takes that of the next cut. It is 5.2% of the residue.
- The residue is no whole crude. In part 2 its cuts were scaled until they add up to its printed sulfur.
- Relatives were left out by family, as in RC-33.20: Urals for Urals and KEBCO, and Arab, Basrah, CPC, Helm, Kirkuk and LSCO for their namesakes.

## Added after the first calculation

Five lines that are no part of the verdict: the ratio with the mean feed of 2, 3, 5 and 7 days, and with the residue left out. The first draft of `docs/twin.md` called the gain from averaging a sign of tanks between
the units. These lines show that the ratio gains as much (0.148 over two days), so that sentence was taken out.

## What this does not show

- Nothing about density, nitrogen or boiling range, and nothing about another refinery.
- Whether the miss comes from the cargoes, the cut points, the mixing in tanks or the unit's other feeds. The paper prints none of them day by day.
- The laboratory measured each crude once. The oil that was processed may have differed.
