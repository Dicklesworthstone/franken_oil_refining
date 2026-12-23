# RC-33.5: plants for the units that had none

Measured on 2026-12-22 on native aarch64 macOS. `test_plant_figures.txt` ran on a clean clone of commit `126e117`. The whole
workspace had passed on the same files (2,670 tests, 0 failed), with eight `xtask` lints at exit 0. The tests ran with
`CARGO_PROFILE_DEV_OPT_LEVEL=1`. Nothing was run on x86-64: every `rch` worker was full.

| Criterion | State | Where it is shown |
|---|---|---|
| Each unit has a source in `sources.tsv`, or a written list of what was tried | Met by a source for all seven | The table below. `tests/fixtures/plant/sources_rejected.tsv` lists 23 more that were read or tried and not used, with the reason |
| `check_figures.py` finds every new figure | Met for every figure that a page prints as text. **33 new figures and the survey stand in pictures, which the script counts but cannot read** | `check_figures.txt`: 53 of 53 sources, 0 failures. Of the 148 new figures in `figures.tsv` it found 115 on their pages, and all 42 tank tests line by line. The next section says how the rest was checked |

| Unit | Plant | Source |
|---|---|---|
| Crude column | 15,300 t/day, 42 valve trays | `radu-2022` |
| Vacuum column | 48,000 bbl/day | `ogj-1992-vacuum` |
| Desalter | Two stages in Southeast Asia, and five days at a US refinery | `mani-2025`, `epa-1977` |
| Sour water stripper | 60 strippers of 1972, and one on a cracker's water | `epa-1977`, `addington-2011` |
| Sulfur plant with tail gas unit | 12.4 t/h of sulfur | `sulfur-2023` |
| Pressure-swing unit | 65,000 Nm3/h, ten beds | `uop-2023` |
| Tanks | 42 measured losses | `ap42-7.1-1997` |

## How the figures in pictures were checked

- **The survey of 60 strippers** (978 cells) was read by eye from a scan. It prints 110 removals that follow from its own
  concentrations. 104 do, within half a percent. The other six were looked at again in the scan: the digits are clear, so the
  print is wrong there. The test names the six. 51 of 52 steam rates agree with the printed pounds per gallon. The other counts water that is
  recycled. A wrong reading that is not part of such a sum would not be noticed.
- **The crude column's flows and tray temperatures** (23 figures) were read off charts, with the chart's own grid lines. The same reading
  applied to the bars beside them gives the printed simulated flows within 1 t/h, or within 2 t/h for the sum of two diesel
  streams. The six product flows and the light ends add up to 98 to 100% of the crude.
- **Phenol on five days** (10 figures) was read by eye once and has no second check.

## What the plants show about themselves

- The sulfur plant's two sour gases bring 0.2% more sulfur than the plant makes. Its stack gas is printed without sulfur, so the
  tail gas unit cannot be scored with it.
- The EPA's own loss equations give 0.43 to 3.15 times the loss that was measured at the external floating roofs. FORL's test
  returns the relative errors that the EPA prints.
- The survey's stripping steam was calculated by its authors from the total and the feed's heating. It is no second measurement.

## What this does not show

- That any model of these units is right. No model has met these plants yet, and no level in `docs/twin.md` changes. RC-33.13 does the
  sour water stripper.
- That the sulfur plant's figures were measured. Its authors call them industrial and do not say how they were taken.
- An independent hydrogen purifier or desalter. Both sources were written by the makers of the equipment or the chemicals. The hydrogen
  purifier's slides carry the maker's mark "confidential", though a trade site hands them out. The table holds eleven numbers from
  them, with the source.
- Measured temperatures of the vacuum column. The article's figures are not online.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the folder of papers as `PAPERS`. Nothing else was changed.
