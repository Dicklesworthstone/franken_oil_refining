# RC-33.16: do the ten printed flooding figures give the crude tower's width?

No. Measured shortly after midnight on 2026-12-23 on native aarch64 macOS, on a clean clone of commit `619fbadd751999ab3d62ccba1501cbad2244a73b`. The whole workspace passed
(2,736 tests in 357 files, 0 failed) with eight `xtask` lints at exit 0 on commit `ef8b0c159a470add7e2ed50e8cf36aa1bbd3e17a`, which holds the same code. The two
differ only in documentation, evidence and beads. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the scripts in the release profile.
Nothing was run on x86-64.

The rule was written on the bead before a flooding law was chosen: foretell each tray's flooding from the other nine, and miss by less than half of
what the average of those nine misses by, with the flows of FORL's tower and with those of the authors' simulation.

| Flows | Surface tension | Miss in points of flooding | Widths that would follow |
|---|---|---|---|
| The average of the other nine | - | 10.08, so the law had to stay under 5.04 | - |
| FORL's tower | by the law | 9.00 to 11.00 | 6.2 to 11.4 m |
| FORL's tower | the same on every tray | 8.71 to 10.76 | 5.9 to 10.8 m |
| The authors' simulation | by the law | 5.60 to 8.30 | 5.4 to 10.0 m |
| The authors' simulation | the same on every tray | 4.99 to 7.86 | 5.1 to 9.5 m |

The ranges run over trays 150 to 900 mm apart and one or two passes of the liquid. One of all the variants with the authors' flows gets under 5.04, by 0.05.
None with FORL's does. So the rule is not met, and no width between 5 and 11 m is to be used.

| Criterion | State | Where it is shown |
|---|---|---|
| The law is published, was read in a print that `sources.tsv` names, and refuses outside the range that the print gives or shows | Met | Fair's chart as three equations in Ujile and Iminabo 2014 (`ujile-2014`). `test_plant_crude_width.txt`: the print's own example comes out as 51.19% of flood, printed 51.3, and nothing is given outside the chart |
| Each of the ten trays is judged with a width set on the other nine, and the miss stands beside that of a copy | Met | The table above. `second_calculation.txt`, `test_plant_crude_width.txt` |
| The width stands with its range over spacings and both towers' flows, and a second calculation gives the same | Met | The last column above. `crude_width_reference.py` works it out without FORL, in 203 rows, and the test compares each of them |
| If the trays can be explained, the state file carries the width. If not, it stays as it is and `docs/twin.md` says why | Met by its second half | `e2e_rc_33_crude_state.txt`: the file has the same BLAKE3 as before, `68cfde8de121c95f5215c33ff4843f983440e2f16cb0fea9774d371396866ae1`, and passes its checks. `docs/twin.md`, section 6, says why |

## What does not fit

- The surface tension comes from a law with parachors (`adewumi-png520`). It misses its own table by +1.1, -3.3, -6.3 and -7.5% from pentane to octane,
  and here it is used for much heavier oil. That is why every row was also calculated with the same tension on all trays.
- The two sets of flows disagree. FORL's tower has 24 to 28% more vapor than the authors' simulation (RC-33.15), and the plant's record does not decide
  between them.
- A crude tower usually has valve trays. Their own flooding equation, which counts the liquid separately, was not tried: no free print of it was found.

## What this does not show

- That the tower has no width, or that Fair's chart is wrong. The paper does not say how its ten figures were worked out, for which trays, or whether the
  tower has one width or several.
- That a better law would do better. The rule was applied once, to one law.
- A height or a tray spacing. The paper prints neither.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
