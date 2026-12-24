# RC-27.1: a refused shipment told that a tank was empty

Commit `67a69d480e060b4db3e6de8496fc8aef5912c1e4`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. The season, its plant and its prices are made up.

**The leak.** In the made-up month a seat may order a shipment from tank 3 or 4. Until now an empty tank refused it with 702, and a tank with
anything in it did not. A seat whose gauges show nothing could take a known amount out, ask for a shipment, and repeat until the refusal came. It
then knew what the tank had held when the month opened, which nobody was to tell it.

**The repair.** A shipment from an empty tank is applied and moves nothing. A lift from an empty tank has always been answered that way. A wrong
tank or a wrong number of quarters is still refused, since a seat can know both.

| Criterion | Where it is shown |
|---|---|
| A minimal replay: two worlds that differ only in what one tank holds, one shipment, two answers | `a_shipment_from_an_empty_tank_is_answered_like_any_other`, with the old rule (`Leak::EmptyTank`) |
| With the new rule the two answers are the same byte for byte, for both seats, both tanks and every number of quarters | the same test, with the new rule: 16 questions. Only the scheduler may ship from tank 3, and the planner is refused 703 there in both worlds. `../RC-27/<host>/asks.csv` has 56 questions in twelve worlds on two days: every question has one answer |
| The attack learns nothing now, and with the old rule it comes within a tenth of a blind guess | `an_empty_tank_does_not_give_itself_away`. In 24 months (`../RC-27/<host>/hidden.csv`) it guesses no better than blind, in 1,440 moves for each tank. With the old rule its error is 5.5% of a blind guess's for tank 3 and 4.3% for tank 4 |
| README's outputs and the recorded seasons compared with the commit before, every difference named | next section |

**What changed in the recorded outputs.** The scripts of five older beads ran before and after the repair, on x86-64. `compared.txt` has every
line that differs, but for the measured seconds of each month in `rc_19`'s rows. The script of RC-31 printed the same bytes.

| Script | What differs |
|---|---|
| `rc_31` (ceilings) | nothing |
| `rc_11_1` (event tables) | `casts.csv`: 1 of 40 rows, seed 10 with the scripted seats, and there only the digest of the season |
| `rc_11_2` (score card) | `seasons.csv` 2 of 800 rows and `card.json` 2 values, seeds 10 and 126 with the scripted seats, and there only the digest. Money, sales and ceilings are the same |
| `rc_09_3` (month through the port) | `refusals.csv`: 6 of 33 rows have another reason text, which no longer says "if it holds anything". `totals.csv`: measured times, and in 3 rows slightly fewer bytes of messages, such as 601,734 for 601,778. Of 300 pairs of twin worlds none differs, before and after. `twins.txt` was only written after |
| `rc_19` (60 seasons of a year) | The seasons of the bare plant, of the planner, of the idle seat and of the one that holds are the same but for measured times. In the 10 random seasons 10,300 moves ran and not 10,053, and 8,799 were refused and not 9,046. In the 10 scripted ones 12,650 ran and not 12,136, and none of 514 is refused any more. Their digests differ, and so do the sizes of the digest lists in `cost.csv` |

In the random seasons of RC-19 the 325 refusals for an empty tank are gone. Two other counts moved with them, because a move that is applied takes
its place in the queue: 496 to 491 for a day without a barge, and 2,542 to 2,625 for two moves at one instant. RC-19's own notes quote the 12,136
moves of the commit before.

The outputs of the README's 117 commands are the same byte for byte as before the repair, on both hosts: `<host>/readme.txt`, printed by
`scripts/e2e/rc_04_readme_examples.sh`. It compares them with the outputs recorded in `tests/fixtures/readme/`, which date from before the repair.

**Who was affected.** Whoever plays without gauges and ships. The planner of RC-10.2 empties tanks, but it only ever lifts.

**Why the twin worlds did not show it.** RC-09.3's notes say so themselves: whether a tank with a gauge holds anything at all was a thing that a
refusal could teach, and "the ranges keep both product tanks filled, so the twins do not test that case". RC-10.2's planner never ships.
RC-27's `asks` puts worlds side by side in which the tanks are empty and in which they are not.

What this does not show:

- That no other answer leaks. RC-27 names what was tried and what was not.
- Anything about the real tank farm (`forl-tankage`). It has no such season yet, and BD-149.2 inherits the replay as a planted case.
