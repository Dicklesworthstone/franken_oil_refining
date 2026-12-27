# RC-33.85: how thick the refinery's oils run, and two mixing rules against two papers

**The rule for the viscosity of mixtures failed its only real test.** Nineteen measured mixtures of diesel and kerosene are missed by 13.8 in 100, where 3 were allowed. All are thicker than foretold, and a plain average of the two oils is nearer. Volumes that add up miss the densities too, by 2.0 and 4.6 kg/m³, where 1 and 2 were allowed. So "Viscosity of oils and of their mixtures" gets level 1.
**Forty-eight more viscosities agree within 0.25 in 100 and prove nothing about oils.** They stand in a paper's figure, and the stamped rule calls them measured. When they were read they turned out to be the authors' own calculation with the same rule.
**The state of the refinery now tells how thick nine oils run** that leave the two crude towers, at 60 or 98.9 °C or both, each with the two ends between which it must lie. A second calculation without FORL's code agrees to 7.8 in 10⁸ of the value.

Recorded on 2026-12-27 (UTC) on a clean clone of commit `ea9d0daef9abe032c8544dfe9f37338ccd813162` on x86-64 Linux. The tests, the day, the year and the end-to-end script also ran on aarch64 macOS, on the same commit. The whole workspace passed on aarch64 on `d4f8ca6f`, which is this stack with RC-33.86 on top (3,799 tests, 0 failed). On x86-64 the push gate ran the tests of the changed crates and of all that depend on them, on this very commit.

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 7 are carried out as written, and a failure is reported as a failure | Met. 1, 3, 4 and 5 fail, 6 is undecided, 2 holds by its letter only | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `judge_output_18.txt`; `day_log.jsonl` |
| The forecast for all mixtures is stamped before any density or viscosity of a mixture is read | **Not met as worded, amended openly.** One of the 59 mixtures with a density, and of the 67 with a viscosity, was read four minutes before the stamp: 5 in 100 diesel from Tema. Every verdict was taken with it and without it, and is the same | `opened.txt`; `forecast.md`, "One mixture was seen too early" |
| Each oil of the two towers has a viscosity at both temperatures or stands in `docs/twin.md` as one without, with the reason | Met | `docs/twin.md`, "How thick do the oils run?" |
| The documents say what the two rules were tested on, how far they miss and what they do not cover | Met | the same section |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Diesel with kerosene, 19 measured viscosities | 13.8 in 100; without the mixture that was seen 14.1 | 3 | **fails** |
| 2. Residue with cutter stock, 48 viscosities | 0.25 in 100 | 20 | holds by its letter, and says nothing about oils: the numbers are calculated |
| 3. Against guesses that know as much | Tema's viscosities: a plain average is nearer (7.5 against 13.8), averaged logarithms cannot be told apart. Burgas' densities: an average by weight is nearly as good (5.1 against 4.6 kg/m³) | at most 0.8 times each | **fails** |
| 4. Densities, 19 and 40 | 2.03 and 4.61 kg/m³; without the mixture that was seen 2.08 | 1.0 and 2.0 | **fails** |
| 5. The authors' own density without shrinking | 27 of 40 within 0.3 kg/m³ | 36 | **fails** |
| 6. The crudes' page, not blind | five residues 12.0 in 100; three middle temperatures 2.2 | 15 and 5; at least four and five | undecided: the page has three oils with three temperatures |
| 7. In the refinery | 792 viscosities, largest difference 7.8 in 10⁸; 2,304 new rows in the day, 1,512 of them empty, and no other line differs; the year is byte for byte the same | 1 in 10⁶, nothing else moves | holds |

The day's digest is `6109d543166550187b9c5c1ee6da5db857b1c8a749a45801fa69bb2ea475566c` on x86-64 and on aarch64. The year's output is byte for byte the same on both, and the same as before.

## The order in which things happened

| UTC, 27 December 2026 | |
|---|---|
| 01:49:26 | The rule is stamped, with the digests of the programs that foretell, judge and read the figure |
| 01:49:41 | The settings are opened. The lines of Tema's table are counted one off, and the mixture with 5 in 100 diesel is read |
| 01:50:13 | The mistake is seen and written down, with the decision to judge with and without that mixture. The two pure oils are opened |
| 01:51:05 | Merey's page: her cuts and two of her residues. She has no oil with three temperatures, which the rule had assumed |
| 01:53:52 | The forecast is stamped |
| 01:54:02 | The answers are opened |
| 02:02 | The marks of the figure are found to be calculated, the kind in `figures.tsv` is corrected before anything is committed, and the program judges |

## What this does not show

- **That the rule for mixtures is right, or how wrong it is in general.** One pair of light oils from one laboratory speaks against it. That table is odd itself: from 85 in 100 diesel on it prints the viscosity of pure diesel, its mixtures are up to 3.6 kg/m³ denser than adding volumes gives, and no error in the shares explains density and viscosity together.
- **Anything about a residue thinned with a cutter,** which is where a refiner needs the rule most. For that a measured set is missing. The Burgas paper reports a fourth residue that was measured, with 8.8 in 100 as the average miss of its own equations. That number was read here, so it is no blind judge.
- **How thick an oil from a reactor runs.** Treated diesel and cracked or coked oils have no number in the file.
- **How thick the heavy oils of a mixture run.** With any Merey in the crude the gas oils and the vacuum tower's residue fall silent, because her page measures nothing above 968 °F. Of the four oils that `crude_choice` tells, only the diesel answers then, from 2.07 mm²/s with Leona alone to 2.17 with 35 in 100 Merey.
- **How far the refinery's numbers are off.** The two ends beside each number say only what the unmeasured parts can do. The error of the rule itself comes on top.
- **That the residue's three pieces are as thick as FORL says.** The residue was measured as one, and how its index is spread is FORL's own guess.

## Said openly

- **The rule called a calculated figure measured.** Neither its author nor the session that read three drafts asked how the marks came about. The paper does not say that they were measured, only that the densities were. So the bead's title says 78 measured numbers where the stamped rule says 126.
- **What the rule said about the authors' index was wrong too.** It says that they use it by volume. The marks fit it by weight.
- **Two judgments could not hold from the start.** The settings showed before the forecast that averaged logarithms lie too near to the rule for Tema's oils (judgment 3), and that the page has too few oils with three temperatures (judgment 6). Both would have been seen earlier by reading the pages with their digits covered.
- **Judgment 5 asks for more than the table prints.** All 13 numbers that miss stand in rows where it prints whole kilograms, and none is off by more than half of one. This was seen afterwards.
- **The limit of judgment 7 was 1 in 10⁹ in the drafts** and became 1 in 10⁶ after a trial on the refinery's day and before the stamp. The rule names the reason. The two calculations divide the residue by curves that each fits on its own.
- **The day checker would have stopped at the new densities.** Burgas prints densities like "1.028.9". The checker of the day's table compares every figure that a row names, and it could not read that form. An earlier trial of mine had called the checker without the figures and so had not seen it. The trial that ran the day's own script did, before the push. About ten older scripts that hand the figures to this checker would have stopped as well.
- **The reader of printed numbers had a gap.** The tests' own reader would have taken Merey's "4,160.5" for 4.16. A new test found it before any result was used. No older row is printed like that.
- **`mixtures_reference.py` differs from the stamped program in its opening text,** which now says what the figure is. `stamped_program.py` is the one that the rule names by its digest.
- **A better judge was turned down.** A thesis of 1989 holds many measured mixtures and allows nothing derived from it to be published without its author's consent. None of its mixtures was read.
