# forl-scenario

What worlds a season is drawn from, and what a stressed set of them says of natural ones (plan §25.6, §34, §38.6, §63.6; BD-148).

## What it does

- **Sets.** `ScenarioSet` is of one family: NF (worlds as often as they occur), ST (one hazard family drawn by another law), MS (gaps that nobody can find out, by design), HC (history in disguise, waves HCW1 to HCW3) or
  FOIL (foils 1 to 7). Only NF gives plain frequencies. The battery's manifest names a set by its digest, so a design depends on its set and a set knows no design.
- **Weights.** `Tilt` holds the natural and the stressed law of one hazard family. The weight of a path is §25.6's: log w = Σ log(h/h′) over the failures + ∫ (h′ − h) dt over the time at risk. It knows all six kinds of law, what
  a repair does to the clock, gaps, censoring and planned replacements. Nothing is capped.
- **Before a run.** `second_moment` is the mean of w² on a planned exposure, and its inverse the effective sample size for each episode. Where a renewal starts an item's age again it is a bound from above, less
  than 0.1% too high in the two cases held against a second program. More exposure than planned is refused when the estimate is made.
- **Estimates.** A `WeightedEstimate` exists only with its `SamplingLawReceipt`. Below a fifth of effective sample, before or after the run, it gives the mean under the stressed law, named as that. A mean weight away from 1, an
  episode that carries too much and a sample without spread give `Indeterminate`.
- **Two arms.** Each arm has the weights of its own paths and a receipt for them. One weight for both needs `common_measure`, which looks whether every episode has the same path in both.
- **Draws.** `SetDraws` gives the streams of a design's seed block by the keys of BD-140 and BD-141. Neither it nor a stream can be printed or asked for the seed.

## Who may use what

- FORL dependencies are `forl-gym-contract` and `forl-runtime` (§60.3). The laws come as data from `forl-gym-contract`, and `forl-events` is not called.
- The failures of a sealed world are drawn by `forl-events` (INV-OWN-04). `Draws::path` is for trying a tilt beforehand.
- Weights are C1: the same on every machine of one kind, with `det`'s `exp`, `ln` and `pow`.

## Refusals

| Code | Subcase | When |
|---|---|---|
| 715 | `two_family_tilt` | a stressed set tilts two hazard families |
| 715 | none (E-M1-14) | arms share a weight though their paths differ, a receipt is missing or is for other episodes, or the arms did not run the same episodes |

The budget is `forl-runtime`'s: 919 without one, 903 when it is used up. A tilt that does not cover the natural law, one that hangs on the state of an item and paths that no law gives are errors without a code: §60.9 has none for
them.

## What is not here yet

- An interval. The standard error is there, and nobody has shown how often an interval from it holds the truth.
- Tilts that depend on the state (OPEN-GYM-06), control variates and weighted estimates in the confirmation lane (M2).
- A season that runs on any of this (BD-159).

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/error.rs", "src/name.rs"] },
  { name = "laws", paths = ["src/path.rs", "src/tilt.rs"], forbid_imports = ["sets", "estimates", "draws"] },
  { name = "sets", paths = ["src/sets.rs"], forbid_imports = ["estimates", "draws"] },
  { name = "draws", paths = ["src/draws.rs"], forbid_imports = ["sets", "estimates"] },
  { name = "estimates", paths = ["src/estimate.rs"], forbid_imports = ["draws"] },
]
```
