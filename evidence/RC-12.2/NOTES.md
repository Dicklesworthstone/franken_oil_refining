# RC-12.2: what an hour costs over generated plants, and two models of it

Commit `dc70492f34a70ac0f967e51ed4db5ba5471ba51a`, native aarch64 macOS on an Apple M4 (10 cores) with no other build or test. Its load average
read 3.9 to 5.2 at the starts, from the test runs before and a system process that keeps half a core busy. x86-64 was not timed at this
commit; an earlier draft read 16 for the gate's plant on a heavily loaded x86-64 host. A plant is named by its components, L0 + L1 units and
tanks.

| Criterion | Where it is shown |
|---|---|
| The grid runs unattended in under 15 minutes | `run-1` to `run-3`: 52 plants in half a minute, the whole script in under one after the build |
| Larger plants lie inside the interval, or the model is rejected | `runs.md`: the product of powers is rejected in all three runs, the sum of work in two |
| The rate at G-SP-03a's size, predicted and measured, with what the gate leaves open and what the plants lack | below, and at the head of each `model.md` |
| At least 90% of the time has a named cause | `runs.md`, last table: 93.3% to 94.0% |

## The rate at the gate's size

G-SP-03a names 180 components, 6 units at L1 and 60 tanks. It says neither how many units are at L0 nor how many cuts a unit sees, and both
matter. Refinery-years per core-hour, over the three runs:

| Units at L0 | Cuts that a unit behind the separator sees | Measured in run 1, 2, 3 | Predicted by the sum of work, with its 90% interval |
|---|---|---|---|
| 14, an assumption | a third | 58.5, 58.4, 58.4 | 58.9 (57.6 to 60.3), 60.1 (58.0 to 62.3), 59.9 (58.7 to 61.1, missed) |
| 31, as in the composed hour of section 13.9 of the plan | a third | 35.2, 35.2, 35.3 | 35.8 (35.0 to 36.6), 36.7 (35.4 to 38.0, missed), 36.4 (35.7 to 37.1, missed) |
| 14 | all | 25.8, 25.7, 25.8 | not predicted: the fitted plants have three rows |

The gate asks for 300. BET-02 falls below 30 after one round of optimising, on BD-094's reading and not on this one. These rates are
readings of generated plants and no bound for a real one:

- **They lack** recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a solver over the whole plant,
  utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims, and a store.
- **They do more than need be:** every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and
  the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.

## The two models

Both are fitted to 30 designed plants and take a 90% interval from 16 random ones that the fit has not seen. Five larger plants check them.

- **Product of powers**, the form the bead asked for: too cheap by 13% to 60%. Rejected in every run.
- **Sum of work** per hour, unit, tank, component, and component of a unit or tank: too cheap by 0 to 7%. Its interval is only 2% to 4% wide on
  either side, so it is rejected in two of three runs. It serves to see which way a cost grows. It is not a forecast to rely on.
- On the larger plants a checkpoint costs 14 to 21 µs, 0.1% to 0.3% of an hour. Its models are rejected in five of six cases, which at that share hardly matters.

## Where the time goes

At the gate's size about 35% of an hour is spent on the receipts of the units' splits and 13% on receipts into tanks. RC-18.6 takes that up.

## How this came about

- An earlier generator let every unit see every cut and read 23. The seven terms of the sum were chosen after looking at that generator's larger
  plants, so those plants were no test of it. The present generator, its plants and its seed came after.
- The first run of the present generator had seed 20261225. It led to a check that found a drum boiling dry in 9 of 134 plants, which is
  cheaper than two phases. The drums were corrected, a test now watches both outlets, and seed 20261226 was taken for the record.
- Three runs at an earlier draft (`34621d38`, the same generator) gave 58.5 to 58.7, 34.3 to 35.3 and 25.7 to 25.9, with a largest miss of
  6% for the sum. There too it was rejected in two of three runs.
- An independent reader, an AI session started for this, went over two drafts. The first time it found that the generator overstated the
  cost. The second time it asked for every run's verdict, for the generated plants not to be called an upper bound, and for this section.
  Criterion 3 was amended for that reason on 2026-12-24. It has not read this file.

## Faults

`faults.txt`: 19 faults planted one at a time in the fit, the interval, the choice of plants, the generator and the timing. The eight tests of
`rc_12_model` notice all of them.

## Files

- `run-1` to `run-3`: every plant timed (`grid.jsonl`) and the script's report (`model.md`). No run and no plant is left out.
- `runs.md`: the three runs side by side.
- `test_rc_12_model.txt`: the test run.
