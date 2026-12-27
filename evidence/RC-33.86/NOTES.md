# RC-33.86: a boiler's pressure over 50 minutes, foretold for five runs of a power station

**The aim was level 4, and it was missed.** When the fire of a 160 MW boiler moves, FORL foretells its pressure within 9.4 in 100 of its movement at low load, but only within 31.6 at high load, where 25 were allowed. "Steam boiler, pressure over time" gets level 3.
**It is still the first part of the twin whose movement follows a plant better than simple guesses do.** Three guesses that know as much miss the two fire runs by 61.6 in 100 and more. The size of the movement is 0.96 and 1.22 times the plant's, without a shift in time.
**The answer to feed water is not covered.** That run is missed by 83.8 in 100, where 60 were allowed.

Recorded on 2026-12-27 (UTC) on a clean clone of commit `d4f8ca6fddc86f939ce9f08e4deb79f58accede9` on x86-64 Linux. The tests, the end-to-end script, the day and the year also ran on aarch64 macOS, on the same commit. The whole workspace passed on aarch64 on the same commit (3,799 tests, 0 failed). On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this very commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 8 are carried out as written, and a failure is reported as a failure | Met. 2, 3, 7 and 8 hold, 1, 4 and 6 fail, 5 is undecided | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `drum_log.jsonl`; `day_and_year.txt` |
| Rule and forecast are stamped before the pressure of any of the five runs, or the steam flow of a fuel run, is read | Met. Stamped at 03:58:26 and 03:58:52, the first strip of an axis opened at 03:59:05 | `opened.txt`; the four stamps |
| The refinery's example says how long the main takes to lose a tenth of its pressure, for all three sizes, and that the sizes are borrowed | Met: 5.5, 10.9 and 21.8 s | `drum_trip.txt`; `docs/twin.md`, "A boiler's pressure, while it moves" |
| The documents say what was set on the plant, which runs were blind, how far the law misses, what a pass proves and what it does not cover | Met | the same section |

## The judgments

A miss is the root mean square of forecast less record, both about their own means, in 100 parts of the record's own movement.

| | Found | Allowed | |
|---|---|---|---|
| 1. Fire, blind | 9.4 of 4.93 kg/cm² at low load, 31.6 of 3.05 at high load | 25 each | **fails** |
| 2. Size and time, blind | 0.955 and 1.216 times as large, best without a shift | 0.8 to 1.25, 30 s | holds |
| 3. Better than guesses | low load: it stays 100, no steel 61.6, at once 463.0. High load: 100, 98.3, 375.3 | at most 50, and nearer by 5 than each | holds |
| 4. Feed water at high load, blind | 83.8 of 0.56 kg/cm² | 60 | **fails** |
| 5. The valve, not blind | 31.2 and 28.3 over the clear samples, 35.2 and 34.8 with every unclear one at its farthest place | 35 each | undecided |
| 6. Steam with the pressure, from the record alone | to the power 0.413 and 0.510 | 0.8 to 1.2 | **fails** |
| 7. The library | 1,800 samples, every one equal to the last decimal of the forecast; the balances miss by 2e-14 at most | 1 in 10⁶, 1 in 10¹² | holds |
| 8. The refinery's day and year | the same bytes as before | the same bytes | holds |

Day `6109d543166550187b9c5c1ee6da5db857b1c8a749a45801fa69bb2ea475566c` and year `0b0006eb3fedbf5c07c8ed7348b65c1351a45236183af28859f4a7b661c0961e` on both machines.

**With nothing set on the plant,** with the 300 °C that the report prints behind the economiser, the fire runs miss by 26.3 and 24.7 in 100. So the one number that was set made the forecast much better at low load and worse at high load.

## The order in which things happened

| UTC, 27 December 2026 | |
|---|---|
| 02:57 to 03:08 | The settings are opened: fuel and feed water of all runs, steam of the two valve runs, sizes, starting pressures |
| 03:10 | One run is given up, feed water at low load. Its pressure is opened to learn how the answers are drawn |
| 03:20 | One number is set on that run: feed water enters at 240.77 °C |
| 03:57 | The review of another session is taken over. It ran the judging program against invented boilers with other physics |
| 03:58:26 | The rule is stamped, with the digests of its programs and settings |
| 03:58:52 | The forecast is stamped |
| 03:59:05 | The strips with the axes' numbers are opened |
| 04:00:40 | The program reads the pressure of the five runs and the steam of the two fire runs |
| 04:02 | Judged, and the overlays of all five runs looked at. No value was struck out |

## What this does not show

- **How water and steel share the stored heat.** The runs measure one thing, the heat that the boiler stores for each bar, to about a fifth. A boiler without steel and with twice the water would pass too.
- **How a boiler answers to feed water.** At high load the pressure moved little, and the plant answered 90 s later than FORL. FORL misses even the run on which its one number was set, by 46.6 in 100.
- **That one temperature of the feed water fits all loads.** Seen afterwards: at low load 230 °C would miss least in the fire run, at high load 280 °C. More steel, 510 t in place of the printed 300, would do as much at high load. The runs cannot tell the two apart.
- **How the refinery's own boilers behave.** Nobody printed their water and steel. They get the power station's for each kilogram of steam, and half and double of it, and stand at level 1.
- **The water level, the electrical output, the superheater and the regulators.** The report prints level and output of the same runs. They stay covered as judges for later.
- **One plant is one plant.**

## Said openly

- **Not everything was blind.** When the rule was written, the authors' own fitted model was known from memory. It is about a tenth calmer than FORL when the fire moves, and its steam goes with the pressure to the power 9/8. In the valve runs the answer lies hidden in a setting, the steam flow. Nobody worked it out, but the flow was seen to sag.
- **A number at one axis can be read two ways.** The lower number of the steam axis on page 92 is 105 or 106. It was decided for 106 before a curve was opened, because every other axis has marks 1, 2 or 5 times a power of ten apart. With 105 the power for high load would be 0.640 and judgment 6 would fail as well.
- **The table of marks was completed once.** It named five marks on an axis that has six. The program stopped before it had written a value, and the mark without a number was added.
- **Judgment 6 may say more about the meter than about the boiler.** A steam meter that feels the root of the steam's density, and is not corrected, would hide a power of one half: 0.91 and 1.01 would remain. That fits, and nothing here tests it.
- **In the first draft one judgment could hardly fail.** The guesses of judgment 3 lose against almost any law, so a limit of 50 in 100 was added to it. The first reader could also have followed a model's curve in place of the plant's. The review found both before the stamp.
- **One page was opened by mistake.** It holds a constant of the authors' level model and no answer.
- **"0.0" for the stamped forecast means equal to its last decimal.** The forecast has five, and half of the last one is not counted as a difference.
- **What is missing here.** The report may be downloaded for private study and not passed on. So this folder holds the forecast's text and the digest of its table, but not the table, because one of its guesses would give back the records. The repository's own excerpt, 255 levels of the moved flows and each tenth pressure, repeats judgments 1 to 4 and 6 with the same outcome. It cannot show a shift in time, and in it judgment 5 holds, because it has only clear samples.
