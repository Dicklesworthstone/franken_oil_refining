# RC-33.84: another crude in the same refinery, and the rule of mixing against twelve measured blends

**The rule that a mixture adds up failed its blind test.** Twelve blends that a laboratory distilled are missed by 1.82 wt% of the crude in their yields, where 0.9 was allowed, and by 0.0181 g/cm³ in their densities, where 0.002 was. Whoever takes equal parts, whatever the shares are, does as well. So "Mixture of two crudes" gets level 1, and FORL's refinery on such a mixture gets level 1 as the rule says.
**The refinery that was built for Leona runs on Leona with up to 36 in 100 of Merey in its usual hour,** and up to 18 to 36 at the month's other settings. It ends where FORL has no measurement for so little oil over the hydrotreater's bed. That is an end of FORL's law and not of a plant.

Recorded on 2026-12-27 (UTC) on a clean clone of commit `3b645805f901c7aa1aa3287d76fc9ac26ecd05f4` on x86-64 Linux. The tests, the day, the year and the end-to-end script also ran on aarch64 macOS, on the same commit. The whole workspace passed on aarch64 on `d4f8ca6f`, which is this stack with RC-33.86 on top (3,799 tests, 0 failed). On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this very commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 9 are carried out as written, and a failure is reported as a failure | Met. 1 to 4 and 9 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `choice_log.jsonl`; `older_numbers_moved.txt`; `aarch64_time_pairs.txt` |
| The forecast for the twelve blends is stamped before any of their yields or densities is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| The whole refinery runs at each of the eight settings on every mixture up to the setting's first refusal, which is listed by name, and no share above it is answered | Met | `choice_judged.txt`; `farthest.txt` |
| The documents say what a heavier crude does to each product, what the rule of mixing was tested on and what it was not | Met | `docs/twin.md`, "The same refinery on another crude" and "Do blends distill as their parts say?" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Six yields of twelve blends | 1.82 wt% | 0.9 | fails |
| 2. Twelve densities | 0.0181 g/cm³ | 0.002 | fails |
| 3. Against the larger part alone, and against equal parts | yields 1.82 against 3.68 and 1.85; densities 0.0181 against 0.0333 and 0.0165 | at most 0.8 times each | fails: equal parts are as good |
| 4. The authors' own estimates with the same rule | at most 0.0051 g/cm³ apart, 3 of 70 numbers beyond the limits | 0.2 wt%, 0.0005 g/cm³ | fails |
| 5. The refinery's books, eight shares at eight settings | 53 runs settle and close to the last count, 11 end where a law ends | every run | holds |
| 6. Beyond the range | every share from 400 to 1,000 thousandths ends in a refusal with a code; in steps of 10 none answers above its first refusal | no answer, no panic | holds |
| 7. Second calculation without FORL's code, 200 and 350 thousandths | 1,317 numbers within the limits | those of RC-33.51 | holds |
| 8. Leona | the year has the same bytes, the day's first hour the same rows; in the other 23 hours 34,394 of 301,368 rows move. At the month's usual setting nothing moves, and at each of the other seven 18 of 38 told numbers do, hydrogen for sale most, by up to 0.99 in 100 | only those | holds |
| 9. Time for 24 hours, three pairs on one host | 1.151 | 1.1 | **fails** |

The day's digest is `36b81615c0c7cceaa91daa18a7635ebd43e3664d3c2bac3d8861244a7bc4bb2c` on x86-64 and on aarch64. The year's output is byte for byte the same on both, and the same as before.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 22:14 | The paper on the blends is fetched and its digits are covered. Its abstract says in words that the rule failed for eight of twelve blends, and the signs of the differences stay visible |
| 23:08 | The temperatures of the densities are read, and no density |
| 23:21:30 | The rule is stamped, with the digest of the program that foretells and judges |
| 23:22 to 23:23 | The seven crudes, the residue and the shares are read |
| 23:24:06 | The forecast for all twelve blends is stamped |
| 23:24:30 | The answers are read, and the stamped program judges |

## What this does not show

- **That these blends are what their labels say.** Three of them are printed with 33, 50 and 67 in 100 of a light crude, and by their density and by their yields they hold 0 to 6. This was seen after the answers. It changes no verdict, and without the three the rule fails too, with 1.15 wt%.
- **That the rule is wrong for a refinery's tanks.** One laboratory made the blends from seven crudes and one residue. Whether light oil evaporated, or whether crudes truly mix otherwise, cannot be told apart here.
- **Anything about what the cuts hold.** Sulfur, nitrogen, metals and carbon residue of a mixture were not measured there. RC-33.24 tested sulfur on a real refinery's feed, and there the rule lost to a simple ratio.
- **That a refinery could run like this.** Nobody measured one. Furnaces, coke drums, pumps and columns keep their size and are asked for more, and nothing checks whether they would hold out.
- **That 36 in 100 is a limit of the plant.** A real bed has an easier time with less oil. FORL has no measurement there.

## Said openly

- **The forecast expected judgments 2 and 4 to hold.** Both fail.
- **The rule was wrong about one thing.** It says that the mixture in the paper's first table is one of the twelve blends. It is a thirteenth, told and not judged.
- **An earlier end of 39 in 100 is withdrawn.** It came from a refinery that kept Leona's flow of gas, density and make-up hydrogen. They follow the oil now. That is also why 23 hours of Leona's own day and seven settings of the month move a little. `aarch64_month_moved.txt` lists the settings' moves. It comes from a probe on the Mac alone: two commits, before and after, with one more example that prints these numbers.
- **Before the stamp another session read the rule** and the program and found nine points, all taken over. The draft would have judged a single blend, and blends without a density.
- **A day has become slower than the rule allows.** `aarch64_time_pairs.txt` holds three pairs, decided before any of them ran, on a machine that other projects kept busy. By processor time the ratio is 1.09. A probe
  that ran afterwards shows the cause (`aarch64_circles.txt`): the recycles are settled in whole micromoles, and nine of the 24 hours go round in a circle before they settle, where two did with the usual hour's gas.
  In six hours the reformer's splitter had to move by a millionth, in one of them by two. The stamped rule (point 6 of its design) and a draft of the documents
  say that Leona never needs that. Both are wrong. The documents are corrected, and the rule stays as it was stamped.
- **An old fault came to light.** Where a light column's whole distillate leaves as vapor, rounding could make its reflux a hair larger than what condenses, and FORL refused a sound column. That was so for about one in twelve random cases. A test holds the mend.
- **A worn catalyst was forgotten, and another session found it.** The tested commits up to the last but one set the hydrotreater's activity and inlet anew
  in a refinery that stands already. A month with a hidden catalyst became an ordinary one. No number of this bead was made with such a setting, and the day,
  the year and the choice of crudes have the same bytes after the mend. This bead's own trials had not run the tests of `forl-world`, which use the same refinery.
  The whole suite ran before any push and failed on six of them, and so would the gate have. The test `a_worn_catalyst_and_a_colder_inlet_stay_in_the_refinery` holds the mend.
- **RC-37's upper wall came from the model and is gone at the usual flows.** In that month a strong catalyst took up more hydrogen than the make-up brought, so the gas over the oil fell out of
  the law's range and the refinery refused. The make-up now follows what the bed takes up from this hour's oil. The website session measured it on this stack: at the usual flows eight of the nine
  catalysts run 11 K colder, at the usual inlet and 11 K hotter, and 11 K hotter all eight give diesel below 2,000 ppm. The ninth lies between two of them. 1200/950/1000 is still refused 11 K hotter,
  unless the catalyst is weak. `evidence/RC-37/` tells of the months before. Too little diesel is now refused for the oil over the catalyst and not for the gas over the oil. Its patch for forl-world's
  tests and texts is part of this commit; two of its sentences were changed here, and it agreed.
- **This bead's own end-to-end script was red on the commit that was to be pushed.** It asked for exactly five tests in `crude_choice`, and the mend above had made them six. All six passed. The last trial on
  aarch64 found it before the push, and the commit was made again. The next bead would have failed in the same script for the same reason, because it adds a test to `crude`; that was found by reading and mended in its own commit.
  The whole suite could not have found it, because it runs no end-to-end script.
- **The push gate refused this commit once, by its clock.** It stops a test program after 1,200 seconds, and `forl-store`'s `bd_034_2_projection` took longer on a host whose disk was slow at that hour (08:33 UTC on 27 December). No test
  had failed, and this commit does not touch that crate. The whole commit was judged again and passed on two hosts, at 10:08 and 10:50 UTC.
- **One end-to-end script of an earlier bead had been broken since RC-33.76,** because it started its Python program where that could not find the module beside it. The first trial of this bead's day found it. The mend and a test that finds such scripts went to main with RC-33.83.
