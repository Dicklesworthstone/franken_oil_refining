# RC-44: a stranger checks a month and its ceiling

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build; the Python runs on one thread. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| Whole numbers, its own library, no code of FORL | `scripts/verify/check_month.py`: it imports `json` and `sys`. A number with a point in it is refused: `test_only_whole_numbers_are_read` |
| Every printed month to the femtogram and the cent | `proof.txt` (20 months without and 5 with a sealed catalyst): all of them hold |
| At most FORL's ceiling, and within one part in a thousand | the last column of `proof.txt`: between 0.999703 and 0.999911 of FORL's own |
| No list of worths proves a bound that a legal player passes | `hunt.txt`: 6,000 made-up months, 0 above the bound, the nearest at 0.999 of it. `field.txt`: on 1 of FORL's own months, with FORL's own worths, 400 dice players each; the best came to 81.9% of the bound |
| Planted lies, and lines for which the proof would not hold | `test_check_month.txt`: `test_every_lie_is_found` plants 25, one at a time, and wants the right reason for each; `test_ships_too_close_together_are_refused` |
| Contract, NS-16, bridge plan, CHANGELOG | in the commit named above |

## Why any list of worths proves a bound

A list of worths says for each half day what a femtogram of every tank and an hour of the refinery's life are worth. Take any legal month and add up what each thing that happened gained by those worths: what a sale
brought above the worth of the oil sold, what an hour made above the worth of its crude, what a ship landed above its price, and what the worth of the stock itself rose by. Everything else cancels. Each of
these gains has a largest value that the program can work out without knowing what the player did, and their sum is the bound. With bad worths the bound is high and useless. It is never too low.

**One step needs care, and the first draft had it wrong.** A ship may be cut short because its tank is full. If ships come so close together that one cannot be unloaded before the next, a player can hold more crude
back than the step counts on, and the bound came out too low. `breaker.txt` has such a line: the draft proved less than nothing for a month that earns well. The program now refuses a line in which the next
ship comes before the tank could have taken the last one. In FORL's months ships come every five days.

**An independent reader found the second draft of the program wrong too, in its first half.** It accepted months that never were. In one of FORL's own lines, 92 landings of minus one hour gave crude back to ships
that never came, and 2.8 million dollars more stood there and held. A ship listed twice held, so did a month without its last day, a refinery that stood by choice, and a sum that was four cents off. The program
plays by the rules of the game now and wants the cent. Each of these lies stands in the test, with the reason for which it must be refused.

The same reader went over the argument for the bound on paper and drove the worths down by descent on 1,112 legal months with odd tanks, uneven cargoes and ships close together. No month passed its bound, and the
nearest met it. `Ceiling::with_exact_hours`, which took FORL's own ceiling down by one to two parts in a hundred, was found right for every activity of the problem.

The Rust test `a_stranger_proves_the_ceiling_from_the_worths_alone` works the bound out a second time in Rust and does not start the Python program. The program's own tests run every night
(`scripts/gate/nightly.py`), and the lines in this folder were read by the program itself.

## How near the ceiling is to what can be earned

The hundred months of RC-35 were judged again under the mended ceiling (`hundred.tsv`, `hundred.txt`). The manager who sees every price ahead gets 99.0% of the ceilings' sum and 99.9% in a middling
month, so in most months the ceiling lies right above what can be earned. The one that plans ahead gets 88.1%.

In 5 months of the hundred even the one who sees everything stays below 90%, at worst at 49.0% in month 2029. There the ceiling is loose and not the player bad. `loose.py`, which shares no code with FORL nor with
`check_month.py`, solves the same problem with another solver (HiGHS in SciPy) and gets 10,665,240 dollars where FORL proves 10,751,339. Without any crude left on a ship it gets 7,169,781. So a third of that
month's ceiling comes from the one step that lets a ship wait with its crude, which a real month hardly can. `loosest.jsonl` holds that month's line.

## What the proof does not prove

- **That a refinery makes these tons.** What an hour makes stands in the line, and the program takes it as given. Whoever wants to check that needs FORL or another model of the refinery.
- **That these are the settings that exist.** The bound holds for the settings in the line. A better one that is not in the line could earn more.
- **Who printed the line.** Nothing is signed. BD-207 stays open.
- **That the plan was good.** It proves how much better any plan could have been, and nothing about the prices, which are made up.
