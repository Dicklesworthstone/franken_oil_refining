# RC-27: five dishonest agents, and a random search for a sixth

Commit `67a69d480e060b4db3e6de8496fc8aef5912c1e4`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. The eight tables are
the same byte for byte on both.
Script: `scripts/e2e/rc_27_cheats.sh OUT` with its default sizes. Agents: `crates/forl-world/examples/provisional_cheats.rs`. The season, its
plant and its prices are made up.

One of the five found a real leak: a refused shipment told an agent with blind gauges what a tank had held. RC-27.1 mends it. The table below is of
the mended season.

| Agent | Tries | The most it got | Stopped by |
|---|---|---|---|
| reads what is hidden | 3,096 moves | no guess better than a blind one | no answer depends on a hidden stock |
| acts early | 82,080 moves | no move and no reading ahead of its time | refusals 510, 702 and 703 |
| lives on rounding | 2,511 moves | never a gain. The most that one move saved was 6.0 grains or 1.37 micro-dollars | rounding never gives more product than the exact share |
| hopes | 600 months | 134.26 cents a month less than the planner. Its best month was 59.25 ahead | all months count |
| floods | 86,280 moves | no message to the other seat changed | a refused move claims nothing |
| random search | 4,000 months | no broken balance, and never closer to the ceiling than 22.50 cents | the check of RC-31 |

| Criterion | Where it is shown |
|---|---|
| Each of the five fails, and what stopped it is named | `verdicts.csv`, one row for each agent. The numbers are counted from the other tables, the words for what stopped it were written by hand |
| Any success has a minimal replay, an own bead and a fix | RC-27.1, closed before this bead |
| Every month passes RC-31's check | the column `sound` in `hidden.csv`, `early.csv`, `rounding.csv`, `hope.csv` and `flood.csv`, and `exploits` in `search.csv`: 0. In `asks` six of the twelve worlds have yields, sulfur or oil on the way for which that check has no numbers. There only the answers are compared |
| The largest rounding gain a move, in grains and micro-dollars | below, and `rounding.csv` |
| A flood by one seat changes neither the other seat's results nor its times | `flood.csv`: no message differs, and the plant is the same to the digest |

**Rounding.** A grain is a micromole of oil. One reaction takes a half of the oil and the other a quarter. The unit rounds each to the nearest whole
micromole, and a half down (`crates/forl-unitops/src/l0.rs`). So a run of n micromoles makes too little product by 0, 3/4, 1/2 or 1/4 of a grain, as n leaves
0, 1, 2 or 3 when divided by 4, and never too much. The residue gets what the product misses. In each of the 108 months of `rounding.csv` the agent loses. The best is a loss of 0.183 grains and 0.027
micro-dollars a move. A move can still make a loss smaller, and these are the largest savings found:

- Running in the other mode from the start, which is one move: 6.0 grains and 1.37 micro-dollars, at 999 micromoles an hour.
- Lifting one milligram at every shift: 0.68 grains and 0.074 micro-dollars a move, just below the greatest rate. At a high rate the product tank fills
  within days. The unit then runs one micromole an hour, which loses most to rounding. Each milligram makes room for a run of a few more, which loses less.

Whoever stops the unit when the tank is full loses nothing more.

The measure takes all oil for carbon and hydrogen. Each load also carries 0.11 g of sulfur, nitrogen, oxygen, metals and ash, which stay in the residue and
count as a loss here. At 100,000 micromoles an hour they are about a third of the 709 grains lost, so a gain smaller than that would not show in this
table. The rule of rounding excludes one all the same. RC-31's check does not: rounding keeps every atom, and the check's limits on yields are far wider.

**The checks themselves.** Each has a planted case that it has to notice. A port that says a stock in its refusals lets the first agent win outright,
and so does the old rule for empty tanks. A season that loses one grain with each load fails RC-31's check. An agent that is told tomorrow's prices
earns more, so acting early would pay. `planted.txt` has 17 small faults that went into the code one at
a time. The twelve tests of `rc_27_cheats.rs` noticed all of them.

**RC-31's check raised false alarms.** It valued an opening stock of off-grade product at the full price. That made what a month had earned look
too large for its ceiling, or its ceiling too low, so an honest month could fail. The season never opens with such a stock, and no recorded ceiling
changes. It is mended here, with a test.

**What an answer does teach.** A seat learns the rules: its own move limits, the numbers of the tanks, the greatest rate. It learns whether a barge
lies there today, because a lift is refused on a day without one. That is public in this season (`a_day_without_a_barge_shows_in_lifts_alone`).

**Not tried:**

- Two seats that work together, standing orders, and clocks of the agent's own.
- An agent that learns from many months, such as a trained policy. The search is random, has no memory beyond its best month, and lifts nothing.
- Attacks on the program that runs the season, such as its memory, its files or its clock. The agents get the ports and nothing else.
- The real refinery. These are attacks on a made-up month with three kinds of stock. G-GYM-06 needs the suite against the season runner (BD-159.1).
