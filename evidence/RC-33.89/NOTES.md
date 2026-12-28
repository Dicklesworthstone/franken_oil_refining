# RC-33.89: the refinery's heat, closed from the crude to the cooling tower

**All five judgments of the stamped rule hold. Three of them had been seen before the stamp.** No plant judges any of this, and no level in `docs/twin.md` rises.
In the first hour of its day FORL's refinery used to get 16.7 MW from nowhere, and 5.1 MW of its pumps' work ended nowhere. Now every heat has a giver and a taker. The refinery pays for that with power: 5.6 MW are left on average where the books had said 6.4, and it has to buy electricity in five hours of the day instead of two.

Recorded on 2026-12-28 (UTC) on a clean clone of commit `4d7d5d5c9b60d7edb07653ee59eeb0c0d5869efa`, on x86-64 Linux and on aarch64 macOS. The whole workspace passed on aarch64 on the same commit: 501 test programs, 3,849 tests passed, 0 failed, 3 ignored. On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on the same commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met: all five are carried out as written, and all five hold | The table below; `rule.md` and `forecast.md` with their stamps |
| A test plants a kilowatt in each group of the balance, and the balance misses by a kilowatt; the second calculation does the same in the day and names the hour | Met | `test_site_balance.txt`; `e2e_rc_33_site_balance.txt` |
| A test takes one end of each transfer away in turn, and the balance fails each time by that amount | Met | `test_site_balance.txt` |
| The documents no longer say that anything is warmed by nobody, or name what still is | Met: three lines are named | `docs/twin.md`, "Nothing for free" |
| What the refinery's power was before and is now stands in the documents, with the cause of each part | Met | The same section, table "What it costs" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. The site closes in each of the 24 hours | Open by 10.9 to 13.7 W while 353 to 434 MW burn, at most 3.2e-8. Of the named lines, in 100 of what burns: steam records at most 0.086, warmer air 0.059, the fuel's warmth 0.093 | 1e-7 of what burns; each kind of named line 0.1 in 100 | HOLDS |
| 2. A second calculation without FORL's code | 2,784 numbers of 24 hours: each line within 1e-9 of what burns, each exchanger's heat within 2.7e-9 and its approach within 1.4e-8 K, each duty within 8e-9; what the trays say of their two heaters lies within 0.14 in 100 | 1e-6, duties as the rule's table says | HOLDS |
| 3. Only what may move moves | 284,064 numbers stand in both days. Outside the rows that may move, 1,597 move by a hair within the rule's limits and none by more. The heat of all fires is the same within 5e-15 | nothing else | HOLDS |
| 4. Day and year on x86-64 and aarch64 | The same bytes: day `f1780db7…`, year `12d891b5…` | the same bytes | HOLDS |
| 5. The month keeps its money and its choices | 100 months for six managers and 100 proofs: no field of money moved, only the power left and the digests. 172 of 172 settings run, and none of 216 hours is refused that ran before | nothing but power, heat and digests | HOLDS |

**1 to 3 had been seen before the rule was stamped, so for them "holds" is no forecast.** The rule and the forecast say so. 4 and 5 were expected to hold and had not been seen.

## What was run on which commit

- **The commit itself:** everything in this folder but the row below.
- **The 216 hours of judgment 5** (8 settings, 9 catalysts, 3 temperatures of the hydrotreater's oil) ran on the draft `81ca26e0` and on `f5a40875`, the commit of RC-33.88, whose refinery is the parent's. 198 run and 18 are refused on both, and none is refused anew. Between that draft and the commit one formula of the deaerator moved into a function of its own; nothing else in the refinery's code changed. The draft never went to main.
- **RC-47's trial** of 200 made-up cargos, slice 1 to 8, gave the same bytes with this bead under it as without it. That was a condition of the session that writes RC-47 for the order of the two, and no judgment of the rule.

## What this does not show

- **That any amount is right.** A closed balance proves giver and taker. With both ends wrong by the same amount it stays closed. That is so for eleven of the twelve fires, every reboiler and every exchanger. `docs/twin.md` lists what holds each duty.
- **The weakest of those** are the crude heater and the vacuum heater, 0.21 and 0.10 MW away from what the trays of their columns say. Column and network take light molecules from different records.
- **Three lines without another end stay:** 0.24 MW between two records of steam, 0.20 of warmer air, 0.36 of the fuel's warmth, in the first hour.
- **INL's drawing** ([OSTI 2480855](https://www.osti.gov/servlets/purl/2480855), Figure 9) was calculated by its authors. FORL's formula asks 1.2773 kg/s of steam where 1.277 are drawn, and the drawing's own rounding is a thousandth. `Water::run` itself is tied to FORL's condenser and feed temperature, so only its formula takes INL's states.
- **Every reboiler's condensate comes back**, which no real refinery manages, and the exchangers' 15 K are invented.

## Faults found on the way

- The first count of the free heat said 5.6 MW, the second 15.2. The third, 16.7, is the one that the closed balance confirms.
- The first design warmed a feed with light vacuum gas oil. That stream has no cooler: it goes hot into the cracker's heater, so its heat would have had to be burnt again. Found while the code was written. The review of the website's session found a remainder that hid a gap, and that nobody held the duties of the steam-heated reboilers. Both were mended before the stamp.
- The second recontactor's drum counted a pump's work as heat. The propane loop takes 464 kW instead of 447.
- The books of the day before this bead miss by the sum of the known gaps, each worked out alone, within 7 W: `old_books.txt`.

## Files

`test_*.txt` are the tests, `e2e_*.txt` and `older_scripts.txt` the end-to-end scripts, `more_scripts.txt` those that start a changed program without reading a day. `day_and_year.txt` has the digests, `judgment_3.txt` the comparison with the day before, `settings.txt` the 172 settings, `months.txt` the hundred months. Files that begin with `aarch64_` are the same on the other kind of processor. On x86-64 twelve of the older scripts, the settings and the further scripts ran beside each other, five at a time, on the same clone and the same programs. `check_figures.txt` compares the figures of the tables with their sources. `opened.txt` says when which page was opened.
