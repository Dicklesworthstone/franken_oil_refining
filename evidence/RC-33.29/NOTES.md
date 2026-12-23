# RC-33.29: a whole refinery's year as one closed network, with its chimneys where they stand

Taranto's block diagram for 2005 does not close. Beside 6,418.55 kt that come in over its lines from outside, 722.4 kt come from nowhere and 749.4 kt vanish. No reading of the drawing makes the sum of the two smaller than 1,471.8 kt. The state file shows these gaps as lines of their own. Nothing in it is foretold, so it stands at level 1.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `e697c9cf242558ec8cfe1fd280b1499fe760d247`. The whole workspace passed there (2,850 tests, 0 failed). It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| Every printed flow, utility and chimney of the sources stands in `figures.tsv` with its page | Met | `check_figures.txt`: 2,097 figures, 0 failures. 235 of all figures in the table stand in pictures, and the script does not check those |
| The smallest misfit is proven by the solver's certificate, and a second calculation without FORL finds the same | Met, by another solver than the design names | `test_whole_site.txt`, `e2e_rc_33_whole_site.txt`. See the next section |
| Every line in the state file is marked printed, following, or a range, and every box balances exactly with its named misfit | Met | 185 lines: 116 printed, 7 following, 20 a range, 42 unexplained. The test balances every box in whole half tonnes. The checker reads decimals and allows one part in 10^9 |
| The five reports stand in `docs/twin.md`, with misfits first | Met | The section "A whole refinery as one network" |
| The checker of the state file reads the new file and finds a planted fault for each of its checks | Met | `e2e_rc_33_whole_site.txt`: nine faults. The file has one step, so a fault in the order of the steps can only show together with one in the times |

## One change against the design

The bead's design names FORL's simplex solver. The example uses its own search for the cheapest flow instead, because all lines join two boxes and all amounts are whole half tonnes. FORL's part is the proof: `forl_opt::check::check` confirms in exact fractions that each answer keeps every limit and that none is better. SciPy's solver, which shares no code with FORL, finds the same 674 misfits and ranges within 1e-7 kt.

## Numbers

| | kt |
|---|---|
| Came in over the drawing's lines from outside | 6,418.55 |
| From nowhere | 722.4 |
| Vanishes | 749.4 |
| Least sum of the two, recycle on top of the printed tar | 1,471.8 |
| The same, recycle inside the printed tar | 1,642.7 |
| The recycle, if its printed number (177.5) is left out | 177.55 to 177.65 |
| Gaps of the drawing for full capacity: least sum | 1,606.7 |

Each of the 116 printed flows was left out in turn. The others give 14 of them back within half a kiloton, 61 lie inside a wider range, and 41 are contradicted, 20 of those by half a kiloton at most. The largest contradiction is 403.6 kt, for the high-sulfur fuel oil that is sold and the gas oil that is bought for hydrotreating.

The state file has 839 rows and 95,643 bytes. Two runs give the same bytes, blake3 `c1c64c4f1650d830030c1ed85f7e477f04122cff38abe061584de6a9b18f277e`.

## What this does not show

- **Where the gaps come from.** Probably nobody drew those lines, since only 27 kt more vanish than appear. That is a guess.
- **One true set of flows.** Only the sum of the gaps is proven least. How it splits between boxes is partly free, and `docs/twin.md` gives ranges there. For the 20 lines marked as a range the file holds one of many possible values, and nobody measured it.
- **Measured flows.** The refinery calls only the flows of the chimneys measured. The tonnes of the drawing come without an origin.
- **Compositions, energy or time.** The network carries tonnes of a year. It says nothing about any day in it.
- **FORL's own units.** None of them runs in this network.
- **Correct chimneys.** Two documents of the refinery differ in the width of E1 by 0.39 m and of E8 by 0.70 m. The flows of the three small ones (E4, E7, E8) do not fit their fuel.
