# RC-33.12: five published units in one refinery

Commit `3732413`, native aarch64 macOS, on a clean clone. On the same clone the whole workspace passed (2,650 tests, 0 failed) and
eight `xtask` lints exited 0. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the script in the release profile. The tests
were not run on x86-64: every `rch` worker was full.

| Criterion | Where it is shown |
|---|---|
| In one connected example the reformer, hydrotreater, amine columns and steam reformer all run on their published models, and every element closes exactly | `refinery.jsonl` and `e2e_rc_33_published_refinery.txt`: the five units with their models, 335.76 t/h in and out, 0 J left over, the same bytes twice. "every_element_and_every_joule_is_accounted_for" and "the_report_names_the_five_published_units" in `test_published_units.txt` |
| For each unit, the network's outlet equals the unit solved alone, to the grain of the ledger | `test_published_units.txt`, three tests. Reactors: every species to the micromole, except the reformer's methane and hydrogen, which take up the rounding of the other 19 and differ by 10 and 12 micromoles in 218 and 8,342 kmol. Hydrotreater: 6 micromoles in 9,190 mol of sulfur. Amine columns: less than a micromole of sulfide in the treated gas, and 2 trillionths of a mole per mole of amine in both solvents |
| A feed outside a model's range is refused with that unit's reason, and no invented card takes over | "a_feed_that_a_model_was_not_made_for_is_refused_by_its_unit": five feeds, refused by the hydrotreater (twice), the steam reformer, the absorber and the reformer, with codes 106 and 110 and the value that was out of range |
| The level 0 rows for these units are gone from `docs/twin.md` | The three rows "… in the plant networks" are gone. The older cards are listed in section 7 as superseded. The script reads each unit's level from `docs/twin.md` and fails when the example claims another |

## What connecting them found

- The absorber's solver cancelled its last digits when a sour gas was washed almost clean, and refused with 107. It now solves the
  stages by an elimination that only adds. `test_plant_amine.txt`: 4, 7, 14 and 28 stages approach the exact limit, the last within
  4 parts in 100 billion.
- The amine units claimed a range from 298 K, but the heat record of hydrogen sulfide starts at 300 K. Their range now does too.
- A recycle guess can leave a model's range on the way to an answer inside it. The solver may now step back halfway, if the caller
  allows it (`test_bd_120_graph.txt`). This run needed five such steps.
- The heat of hydrotreating had been worked out at 25 °C. At 345 °C it is a fifth larger, so the hydrogen taken up for each sulfur is
  now three moles instead of four.

## What this does not show

- That the network predicts a plant. The four plants never stood on one site, and what joins them is invented (the module `joints` of
  the example): perfect separators, the recovery of the pressure-swing unit, the purge and the coolers' temperatures.
- New evidence for the units' levels. Only the steam reformer runs here with nothing fitted: 824 °C at the outlet where the plant had
  800, and 6.6 mol% of methane where the plant had 10.3. The hydrotreater's activity and the reformer's three factors were set on these same
  units, so their closeness to the plant proves nothing.
- The amine circuit at this gas. It holds 4.6% of hydrogen sulfide at 52 bar. The plant that set the circuit had 0.3 to 0.4% at 27 to
  30 bar.
- Change over time. Every hour is a steady state of its own (RC-33.6).
- Heat recovery, compressors, and the shift of carbon monoxide. None is in the network.

In the records, the build folder is written as `$CARGO_TARGET_DIR`. Nothing else was changed.
