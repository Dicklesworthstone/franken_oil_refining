# RC-33.54: a crude's residue in pieces, and a vacuum tower behind the crude tower

**Both judgments on the pieces hold.** The sulfur of the cut from 490 to 540 °C follows from the two cuts below it within 8.95 in 100 (36 crudes, root mean square, 10 allowed) and its density within 0.0063 g/cm³ (37 crudes, 0.010 allowed). Leona's residue is divided that way and goes through the vacuum tower of Luján de Cuyo, behind the crude tower and in the refinery that starts from crude. No plant ran this crude through this tower, so the tower stands at level 1.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `7d3541a08c1a6c7f907979f5d50b4a3fca26a1a2`. The whole workspace passed on the same host on the same commit (3,149 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any continuation of sulfur or density and any vacuum tower on Leona was calculated, and the text says what had been seen | Met: 09:40:55 UTC, judgments 1 to 3 calculated and posted at 09:42:16. The amendment on the density limit was posted at 09:49:18, before the tower was calculated | The bead's description and comments |
| Judgments 1 to 3 are carried out as written, with their rivals, and a failure is reported as a failure | Met. All three hold | `test_residue.txt` |
| Every element and all heat close to the count in the vacuum tower and in the whole refinery | Met, nickel and vanadium with them. Heat closes to 0 J | `test_crude_vacuum.txt`, `test_crude_refinery.txt` |
| A second calculation that shares no code with FORL agrees within the limits | Met: 206 numbers of the pieces, the 37 crudes and the tower, at most 0.100 of what is allowed, and 581 of the refinery | `log.jsonl`, `second.txt`, `test_crude_refinery.txt` |
| A division that would leave a negative amount is refused, and pieces that add up to the residue are given back | Met | `test_residue.txt` |
| There is one Leona: no test, example or document still uses the curve that ran straight up to 900 °C, and the text says what the change moved | Met. No tray of the crude tower moves by more than 0.7 °C, no product by more than 0.05% | `docs/twin.md`, "A real crude in the network's components"; `test_crude_network.txt` |
| `docs/twin.md`, both `CONTRACT.md` and the bridge plan say what the tower's products are worth and what coker and cracker may take from them | Met | `docs/twin.md`, "An assay's residue in pieces" and "The vacuum tower behind it"; `CONTRACT.md` of forl-assay and forl-flowsheet; `docs/delivery/bridge_plan.md` |

## The judgments

| Root mean square miss of the next cut | Allowed | From the last two cuts | The same as in the last cut | Everything above 490 °C as one |
|---|---|---|---|---|
| Sulfur, 36 crudes, in 100 of itself | 10 | 8.95 | 15.7 | 53.6 |
| Density, 37 crudes, g/cm³ | 0.010 | 0.0063 | 0.0183 | 0.0654 |

It is no blind forecast. The rule was written before the calculation, but the crudes' figures had been in FORL since RC-33.20.

## What was changed or found after the rule was written

- **The assay does print metals for its cuts.** The rule said it did not. Corrected on the bead at 09:41:28 UTC, before anything was calculated.
- **The densest cut that FORL takes** went from a gravity of 1.044 to 1.076. The last piece of the residue is denser than the old limit. The reason, from the same print of the Bureau of Standards, stands on the bead since 09:49:18 UTC, before the tower was calculated. Three of the 37 crudes were refused before, now none is. No result that rests on them changed. One test expected the refusal of a crude of 637.5 t/h in 720 m³/h. The limit allows its heaviest cut now, so `plant_crude_tower` refuses the same crude in 700 m³/h instead.
- **Metals in the heat books.** Nickel and vanadium count there as the metals themselves, with 0 J/mol. The rule did not name this choice. Posted on the bead.
- **The checker of printed figures had a fault.** Three limits of Leona's assay (nickel below 5 twice, carbon residue below 0.05) were not found on their page. `check_figures.py` took `<5` in the page for the start of a tag and cut it out. It now takes for a tag only what begins like one. The numbers themselves were right.
- **Where the 37 crudes are judged.** The test plan put them into forl-flowsheet's test. They stand in forl-assay's, where the law lives.
- **One crude, Kuwait L, prints no density from 540 to 550 °C.** For the rival that puts everything above 490 °C together, the cut below stands in. Its sulfur ends at 490 °C, which is why only 36 crudes judge the sulfur.

## What moved in older results

The crude tower's slices are 14.9 °C wide now instead of 15 and go up to 700 °C, and the residue is three components instead of one. The largest change of a tray is 0.65 °C, that of a product 0.045% (the gas). The diesel cuts bring 7,330 ppm of sulfur instead of 7,386, and the reformer's last outlet is 515.17 instead of 515.06 °C. The reflux on Leona is 1.71 times the liquid product instead of 1.63. The state file for the 3D scene has not changed by a byte. The older refinery (`published_refinery`) prints the same numbers to the last digit. Its three receipts are new, because they hash the table of atomic weights, which now names nickel and vanadium (`old_programs.txt`).

## What this does not show

- **That a plant would make these products.** Nobody ran Leona through this tower. On two real plants the same trays missed the gas oil by 11 points of the crude and by 7 to 14 of the feed.
- **How much gas oil the crude holds.** The yield up to the tower's cut point follows from a curve that nobody measured above 541 °C. Three curves give 52.7, 53.4 and 52.9 in 100 of the residue.
- **That the line holds above 540 °C,** or for nitrogen, hydrogen, metals and carbon residue. Nothing measured was found for that.
- **How much metal a real gas oil holds.** The trays are ideal, and no droplets of residue fly along with the vapor. The numbers are a lower bound.
- **Whether the assay is right.** Its wider residues print 4 to 5% more sulfur and 6 to 8% more vanadium than the narrow cuts inside them add up to.
