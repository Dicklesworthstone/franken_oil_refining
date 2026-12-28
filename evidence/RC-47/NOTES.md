# RC-47: what a parcel of another crude may cost the whole refinery

The first trial ran with the program of commit `6122bc946ba19e13ce26a5bdae2712cd893ab841`, the second trial and the cards with that of `cf1346482e59ba938f0149e8646cb58772d14100`. Both are drafts of the landed one, `9689b0e4aadee6da927a18878272bde8959c5736`. The tests ran at `035e892f142bdb55f85ff1d723c11ecc6c37d95e`, the last commit of the same push.
Between the second trial and the landed commit the month's hours got faster (RC-40) and the refinery's heat balance was closed (RC-33.89). Neither changes what a setting makes of its crude, and `slice_again.txt` shows it for eight cargos.
x86-64 Linux with 128 threads shared with other work. Release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| The break-even value of one parcel with the proven bounds of both plans, less than 0.05 dollars a barrel apart; the month without the parcel holds what was bought before | `cards.jsonl`, two parcels on day 0 of month 1. For 20 hours of oil (82,936 barrels) 69.139366 dollars a barrel, for 40 hours (165,872 barrels) 69.024003, and both bounds agree to the last digit that is printed. `test_refinery_month.txt`: `the_weeks_of_a_month_are_the_months_own`, `what_is_left_out_of_a_plan_changes_what_a_parcel_is_worth` |
| The terms add up to the cent, a program without FORL proves the bounds, and HiGHS finds the same value | `check_card.txt`, by `scripts/verify/check_card.py`; `second_crude.txt`, by `second_crude.py`: four plans, at most 0.0000005 dollars a barrel apart |
| It pays one step below its value and not one step above | `test_refinery_month.txt`: `a_parcel_pays_one_step_below_its_worth_and_not_one_step_above` |
| The value with the certificates decides, the printed prices stand beside it and are named | `cards.jsonl`: `prices_are` and `decides`. At the printed prices the two parcels are worth 72.079532 and 72.046124 |
| Which mixtures there were to choose from, and why the others are missing | `cards.jsonl`: `shares`, `ways` (20 of 24) and `refused`, each with its reason |
| 170 to 190 of at least 200 parcels inside the range, by a file that was stamped before | The first trial **failed** with 168. The second, with a new rule, a new seed and 200 new parcels, passed with 187. Both rules, their stamps, every parcel and the count are here |
| Four planted faults are found | `planted.txt`: six, the four that are asked for and two more. `planted_checker.txt`: seven in the checker |
| Contract, NS-01's row, bridge plan and CHANGELOG say what is made up and left out | in the commit named above |

## The two trials

**The first one failed.** Its range was as wide as for a normal distribution, 1.645 spreads to each side. 168 of 200 parcels were worth something inside it, 17 less and 13 more, and two had no range. If the range had held 90 in 100, 168 or fewer would have come
up 5 times in 1,000.

**The second one passed.** One number was changed, the width, from 1.645 to 1.871. It is the 181st smallest distance of the first 200 parcels. The new rule was stamped before its seed existed. 187 of 200 lay inside, 3 below and 5 above, and 5 had no
range because the exact fractions outgrew 128 bits. They count as outside. For two of these, 109 and 144, the cargo's own price did not come out either. The old width would have held 176 of these 200.

**What the pass says, and what it does not.** The parcels are drawn with the same spread that the range is made with. So the range is right for this refinery, this planner and such misses. That real parcels of Merey lie so far from their papers rests on three crudes that two
laboratories cut, and none of them is Merey. A trial like this passes 55 times in 100 even if the range holds 85 or 95 in 100, so it does not prove 90.

**Which cut moves the price.** `python3 cuts.py` (it needs numpy) prints `cuts.txt`.

**What is not kept.** The contract says that in 43 months, planned with Python's integers, the coarsest yields took 0.1 to 2.9 cents off a barrel, and CHANGELOG that an independent reader found ten faults in the first draft.
The outputs of both are not here.

## Files

- `python3 count.py first_trial.jsonl 608344029339971612` and `python3 count.py second_trial.jsonl 956346111013128033` print `count.txt` again. Each seed is the number that the first 15 hexadecimal digits of the SHA-256 of DigiCert's answer make
  (`first_rule.md.digicert.tsr`, `second_rule.md.digicert.tsr`).
- Each trial was run in 25 slices of eight parcels. Their lines stand here one after the other, each slice with its own count at its end. Of the 25 last lines, `lane=synthetic gate_eligible=false`, one is kept.
- The rules name the SHA-256 of the programs that ran. The programs are not kept here.
- Before the first trial eight parcels of seed 7 were tried twice. They do not count. The first rule tells what came out.
- The card for 40 hours carries the range: 67.4519 to 70.7143 dollars a barrel. The one for 20 hours says that none was tried for so small a parcel. `refused_of_sides` counts the settings that FORL refused with the papers' Merey and with each of
  the fourteen others that make the range: 2 to 5 of 24.
- `check_card.py` was wrong once. When the two cards of a parcel were planned with yields that were rounded to different places, it said that they were about different weeks. Both cards here are such a case. It now rounds the finer one down and compares. The
  seven faults in `planted_checker.txt` were planted in that part.
