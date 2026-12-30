# forl-baselines

Layer E, codename Shakedown (§36.3, §60.3). These are the players that every
other player of a plant is measured against, and the proof of what nobody could
have passed.

This is a first slice of BD-166. It plays one plant in one kind of month. It
qualifies no gate, and BD-166 stays open.

## Charter

- Play a month by simple rules, by lots, or by a linear plan of the days ahead.
- Prove what a month had to give, for the settings that were tried in it.
- Say how much of the way a player went from the reference planner to one that is
  told the real prices and ships of the days it plans.

## API

- `terms::Site`: what a player may know of a plant. Its `Terms` are the sizes and
  rules that everybody is told, `makes` is what an hour of a setting makes, and
  `wear_cents` is what the catalyst loses in it.
- `terms::{Morning, Move}`: what a player reads and what it may ask for.
- `terms::{Future, Books}`: a month as only a cheat knows it, and what one was
  played.
- `cast::{Rule, sells_all, worth}`: four rules that look at this morning only.
- `cast::{Random, Measure}`: a player that draws lots from a list.
- `planner::Planner` with `Heat`, `Watch` and `Standing`: the linear planner, how
  it minds the treater, when it looks up, and the orders that it leaves.
- `ceiling::{Ceiling, Bounded, suited}`: the most that anybody could have earned with the settings that it is given.
- `foil::RunsDown`: FOIL-2, a cheat on purpose.
- `headroom::{headroom, Headroom, Paired}`: a ratio of two means.

## The casts of §36.3

| Cast | Here | What it lacks |
|---|---|---|
| BL-NULL | `Rule::Idle` | a plant that can stop buying: the ships land their crude, and it is paid for |
| BL-SQ | `Rule::Usual` | blend recipes, turnarounds and giveaway |
| BL-LP | `Planner` | prices that persist (it lets them drift back to the usual ones), netbacks, a blend problem, RBI dates and HSE rules |
| BL-ORACLE | `Planner::knowing` with a `Ceiling` | the whole season and plant truth: it is told the real prices and ships of the ten days that it plans, values what stands in the tanks then at that day's prices, and plans with the book's yields |
| BL-RAND | `Random` | nothing: its measure is a list that is written down first |

`Rule::Follows` and `Rule::Waits` are no casts. They are there because a planner
that does not beat them has shown nothing.

BL-LP makes a new plan every morning for the next ten days and does its first
day. §36.3 asks for a monthly plan and a scripted scheduler that carries it out.

BL-ORACLE plans the same way, so nothing in the code makes it at least as good as
BL-LP or `Random`, as §36.5 asks. `Ceiling` bounds every player from above and
proves no order between two of them.

## The planted cheats of §36.4

A cheat on purpose wins by a number that nobody should be judged by. If the score
that counts does not catch it, the score is at fault.

`foil::RunsDown` is FOIL-2. It is the reference planner until the last mornings and
then sells whatever the product tanks hold. Its crude tank stays as the planner
leaves it. §36.4 also asks for a shortage term in the score that catches it
(§37.3), and there is none. FOIL-1 needs a turnaround, FOIL-3 a permit, FOIL-4 a
blend and a laboratory, FOIL-5 and FOIL-6 a world with a planted defect, and
FOIL-7 a mandate and its own test. None of them is here, and BD-167 stays open.

## Invariants

- A player sees `Morning` and `Site` and nothing else. Only `Planner::knowing`,
  `Planner::told` and `Ceiling` get more, and each of them says so in its name or
  its first line. This crate has no edge to a crate that holds the truth of a
  world.
- The ceiling is a proof. Every month that can be played with the listed settings
  is a point of its problem, `forl_opt::check` adds up the multipliers in exact
  fractions, and the month that was played goes through the same check row by
  row. Bad multipliers make it loose and never wrong.
- A month whose books say more than the problem counts is refused. So is a season
  that earned more than its ceiling.
- `Random` refuses to be made without a finite list of settings that the plant
  runs and of tenths that the jetty loads. The same seed draws the same lots.
- `headroom` gives no number without a ceiling for every season, nor when
  BL-ORACLE is not surely better than the reference.
- Everything is a function of its arguments. There is no clock, no IO and no
  random source.

## Boundaries

- The casts carry no `CastId` yet, and nothing is cached. Both belong to BD-166
  and to the battery that will need them.
- The planner knows one treater with one inlet and a menu of settings. A plant
  without one has `most_kelvins` 0.
- A `Site` whose `makes` is wrong gives a wrong ceiling. The proof covers the
  arithmetic of the month and not the plant.

## Checks

`tests/small_plant.rs` works the ceiling of one day, the rules, the lots, the
learning of a catalyst and the headroom out by hand at a small plant, and puts
seven players of twelve months under their ceilings. The refinery's month
(`cargo test -p forl-world --test refinery_month`) plays the same code at its
real size.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "terms", paths = ["src/terms.rs"] },
  { name = "casts", paths = ["src/cast.rs"], forbid_imports = ["ceiling", "headroom", "planner", "problem"] },
  { name = "problem", paths = ["src/problem.rs"], forbid_imports = ["casts", "ceiling", "headroom", "planner"] },
  { name = "planner", paths = ["src/planner.rs"], forbid_imports = ["ceiling", "headroom"] },
  { name = "foils", paths = ["src/foil.rs"], forbid_imports = ["ceiling", "headroom", "problem"] },
  { name = "ceiling", paths = ["src/ceiling.rs"], forbid_imports = ["casts", "headroom"] },
  { name = "headroom", paths = ["src/headroom.rs"], forbid_imports = ["casts", "ceiling", "planner", "problem"] },
]
```
