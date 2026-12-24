# RC-33.62: a day of the refinery that starts from crude, in one file for a 3D scene

**A scene can now draw the whole refinery from crude, with both towers tray by tray.** `crates/forl-flowsheet/examples/crude_state.rs` writes 24 hours of 6,968 rows each, for 437 streams and places. A reader that shares no code with FORL closes every element and every joule of the units to the count, and every tray to 2.6e-14 of what its tower takes in, where 1 part in 10^9 was allowed. All six judgments hold, the sixth as amended.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `6c635409521f287abd5f816d60215dba39ed7eb7`. The whole workspace passed on the same host on `121815bb`, which has the same code of both beads, on an older main (3,342 tests, 0 failed): main has since gained a test of forl-world (`rc_13_order`), two scripts, registries and documents of RC-13.2 and RC-13.3, which passed a suite of their own (`543ac8df`); `cargo check` and ten lints passed on the commit that was pushed. Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 6 are carried out as written, and a failure is reported as a failure | **Met as amended.** Judgment 6 asked that the older files keep their bytes. `plant_state` does not. Its limit was changed to 1 part in 10^8 before the day was written, because the hydrotreater's count had to change | `log.jsonl`, `older_files.txt`, `amend1.md`, `amend2.md` |
| Every row names its source, and every unit has the level that `docs/twin.md` gives it | Met | `log.jsonl` (`origins`, `levels`), `test_crude_state.txt` |
| The checker finds one planted fault for each of its checks | Met: 17 of 17 | `log.jsonl` (`self-test`) |
| The file says which of its numbers are invented, among them the pace of the cracker's runs | Met: level 0, and the header's lines about the day | `crude_state.rs`; `time.txt` has the file's digest |
| `docs/twin.md` says what a scene can draw from this file, what is not in it and why, and which file is for what | Met | `docs/twin.md`, "A day of the refinery that starts from crude" and "Which refinery is for what" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Elements of every unit; heat and work | 5,040 and 720 balances, exact | exact | holds |
| 2. Kilograms and heat over trays, strippers, condensers and coolers | 4,128 balances, at most 2.6e-14 | 1e-9 | holds |
| 3. Each product in both layers | 1,320 comparisons, at most 9.8e-13 of the feed | 1e-9 | holds |
| 3. A tower's inner heats against the ledger's | 48 hours of a tower, at most 0.14 in 100 of the heater's heat | 1 | holds |
| 4. Printed numbers | 2,136 equal their figures, 120 values their dated runs | equal | holds |
| 5. An hour by itself, and two whole days | the same bytes | the same | holds |
| 6. `plant_state` before and after | 8,199 of 62,760 numbers moved, at most 5.5e-9 of the largest of their kind | 1e-8 (amended) | holds |
| 6. `crude_tower_state` before and after | the same bytes | the same | holds |

A whole day takes 90 s on the busy build host.

## What went wrong on the way

- **The first program refused the day.** One hour went round in a circle, and eight left the range of the hydrotreater's law, because more diesel flowed each hour. The diesel now falls by a fifth of a percent each hour. That is as invented as the growth was.
- **There were three reasons for circles, and I named one.** The first amendment blames the count of the removed share, in billionths. That was one cause. The second was a heat rounded to whole joules before the outlet temperature was looked for. The third was a loop that nears its answer from one side. `amend2.md` corrects the first amendment. Before both, two other suspects had been named without a measurement, and both were wrong.
- **The first guard against the count guarded nothing.** The first amendment asked for steps of 20 µmol of hydrogen. With such steps the bed's answer does not move at all, and the test passed with both faults planted. The test now takes steps of 10 mmol and holds two limits. `planted.txt` shows that each of the four planted faults is found.
- **The first form of the file could not be judged by point 3.** It said how much moves between a tower's products, and not between which. The rows `moved_in` and `moved_out` were added, and no other row changed.

## What this does not show

- **A day that a plant lived.** The hours are 24 steady states. The diesel's fall is invented, and the cracker's 24 runs of a real plant lie 7 to 56 days apart.
- **That a real refinery with this crude would run so.** No plant has checked the whole (level 1).
- **Sizes.** No source prints the towers' diameters, the distance between their trays, the riser's size or the catalyst in it. The file says so for each.
- **What the fuel of the towers' heaters is.** The heat given to the oil is there. It starts from cold oil, since the network has no preheat train.
- **That every loop settles.** The step out of circles freed the two hours that needed it, and 115 of 119 made-up loops. A loop that no step frees ends in a refusal.
