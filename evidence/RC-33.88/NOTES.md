# RC-33.88: the water level in a boiler's drum, foretold for a power station

**The forecast failed all five judgments.** The law that was foretold and stamped misses the level by 53 to 106 in 100 of its movement. After a change of the fire it lets the water swell about four times as much as the plant's did.
**That law is not in FORL.** In its place stands the law that Åström and Bell published in 1998. It was run only after the judgment, and its authors shaped it on these very records. It misses by 26 to 73 in 100 and would fail four of the five judgments too. "Steam boiler, water level over time" gets level 1.

Recorded on 2026-12-27 (UTC) on a clean clone of commit `75d00defc5ebcadc6349877cb0f0d551f4c1ccd2` on x86-64 Linux. The tests, the end-to-end script, the day and the year also ran on aarch64 macOS, on the same commit. The whole workspace passed on aarch64 on `f5a40875`, whose Rust code is the same (3,810 tests, 0 failed). On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this very commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 7 are carried out as written, and a failure is reported as a failure | Met. 1 to 5 fail, 6 and 7 hold | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `stamped_law_*.txt`; `drum_log.jsonl`; `day_and_year.txt` |
| Rule and forecast are stamped before the level of any of the five runs is read | Met. Stamped at 06:16:31 and 06:17:06, the first strip of an axis opened at 06:17:14 | `opened.txt`; the four stamps |
| The refinery's example says how the level moves in the first minutes after half or all of the fire is lost, and that the sizes are borrowed | Met as amended: 90 and 207 mm lower after five seconds | `drum_trip.txt`; `docs/twin.md`, "The water in its drum" |
| The documents say what was set on the plant, how far the failed law and the law in its place miss, and that the second was run only after the judgment | Met as amended | the same section |

**Two criteria were amended openly.** The third asked the example to say that the law cannot follow a boiler without fire. That was true of the failed law. The one in its place can, so the example tells it. The fourth asked what a pass proves. Nothing passed.

## The judgments

A miss is the root mean square of forecast less record, after the best straight line is taken off both, in 100 parts of the record's own movement.

| | Found | Allowed | |
|---|---|---|---|
| 1. Fire, blind | 64.5 of 49 mm at low load, 106.2 of 68 mm at high load | 35 each | **fails** |
| 2. Size and time, blind | 1.44 and 1.46 times as large; best when moved by 0 and 50 s | 0.75 to 1.33, 30 s | **fails** |
| 3. Better than four guesses, blind | the best guess misses by 32.4 at low load and 65.0 at high load | nearer by 5 than each | **fails** |
| 4. Steam under the water, blind: how the level bends after more fire | 17 and 11 mm for each kg/s of oil, where 64 and 46 were foretold | half to double | **fails** |
| 5. The valve | 62.3 and 53.2 | 40, and nearer by 5 than each guess | **fails** |
| 6. The library, with the stamped law | largest gap 0.0136 mm on x86-64, 0.0136 mm on aarch64 | 0.1 mm | holds |
| 7. The refinery's day and year, and RC-33.86's pressures | the same bytes, and all 1,800 samples as stamped | the same | holds |

They come out the same with every unclear sample at its nearest and at its farthest place.
Judgment 6 was run on the draft commit `8554baa5`, which never went to main. `stamped_law_drum.rs.txt` is its code. **By the letter of the rule it earns level 2. The row stands at 1,** because the law that earned it is gone.

## The law that is in FORL now

| Run | The level moves by, mm | Foretold, and failed | The law in FORL | The same with the constant of the authors' program | Weight of the water alone | Water that swells as it warms |
|---|---|---|---|---|---|---|
| Fire, low load | 49.1 | 64.5 | 25.8 | 20.4 | 59.9 | 32.4 |
| Fire, high load | 67.7 | 106.2 | 73.0 | 70.7 | 69.8 | 68.7 |
| Valve, low load | 53.5 | 62.3 | 48.7 | 42.5 | 83.8 | 83.9 |
| Valve, high load | 51.4 | 53.2 | 26.1 | 28.5 | 39.2 | 46.6 |

- **Which of the two versions** was decided at 06:39 UTC, before the text's own misses were known. The report's text says how long the steam stays in the drum by its equation 20. The program in its appendix has 600 kg of steam in that place. FORL follows the text: it has one fitted number less, and with 600 kg the refinery's boiler at 39.5 bar could not stand still at all.
- **It would fail judgments 1, 2, 3 and 5.** Judgment 4 would be undecided. Its size is right, 0.95 and 1.08 times the plant's.
- **At high load it is no nearer than the guesses** when the fire moves. No change of the steam flow, of the steel or of the way of the steam through the drum mended that.

## The order in which things happened

| UTC, 27 December 2026 | |
|---|---|
| 04:55 to 05:24 | A law for steam that rises through a pool is chosen, measured by others in other vessels (Kataoka and Ishii, Argonne 1986) |
| 05:26 | One run is given up, feed water at low load, and its level opened |
| 05:39 to 05:47 | On that run it is decided that the cold of the feed water goes down with the circulating water. The first law let it condense steam in the drum |
| 06:04 | The review of another session is taken over. It found the strongest guess, water that swells as it warms, which the draft of the rule had left out |
| 06:16:31 | The rule is stamped, with the digests of its programs |
| 06:17:06 | The forecast is stamped |
| 06:17:14 | The strips with the axes' numbers are opened, then the level of the four judged runs |
| 06:19 | Judged |
| 06:21 to 06:23 | The authors' law for the drum is opened and run |
| 06:39 | It is chosen for the library, in the version of the text |

## What this does not show

- **Why the forecast failed.** The steam in FORL's drum moved far too much, but no single factor on it repairs all four runs. The cause is not known.
- **That the law in FORL is right.** Its authors tried several forms of their equation 19 on these records and took the one that fits. A small miss here proves nothing.
- **How the water stands in the refinery's boilers.** Nobody printed their drums. They get the power station's for each kilogram of steam. The law was made for 108 to 132 bar, and they stand at 39.5.
- **One plant is one plant,** and its level is now spent as a blind judge.

## Said openly

- **The forecast expected two of the five judgments to hold,** 2 and 4. They failed as well.
- **The law was chosen on the given-up run,** and even there it only tied with the weight of the water, 21.8 against 22.9 in 100.
- **One run was not read.** The feed water's run at high load was to be told and not judged. Its page lies crooked by more than the stamped reader allows. A wider search was tried for it, met two more faults of the scan, and was given up. The four judged runs were read with the stamped programs.
- **One number is set on this plant,** by RC-33.86 on a pressure: feed water enters at 240.77 °C. At the printed 300 °C the failed law misses by 46.1 and 87.1 in the fire runs.
- **A wrong sentence was sent to another session and taken back:** that the authors chose their numbers on these runs. The report says that they rest on construction data, some of it crude, and that the form of equation 19 was chosen for its fit.
- **What is missing here.** The report may be downloaded for private study and not passed on. So this folder holds the forecast's text and the digest of its table, but not the table, whose guesses would give back the records. The repository's own excerpt has each tenth level of five runs. It repeats judgments 1, 2, 3 and 5 with the same outcome. Judgment 4 needs the whole record.
