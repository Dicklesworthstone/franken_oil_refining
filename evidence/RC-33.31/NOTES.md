# RC-33.31: what goes up the stack of a hydrogen plant, foretold from its hydrogen alone

The forecast holds. It misses dry flow, water and carbon dioxide of ten stack tests at a hydrogen plant in Detroit by 7.0% (root mean square), where the rule allows 10%. NETL's design study, scaled by the hydrogen, misses by 19.5%, and EPA's factors for natural gas by 32.6%. By the rule the stack of a hydrogen plant stands at level 3. A copy of the first test does as well as the chain, but it needs a test of this plant.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `9154132ede3996afad21003034600faf0a1e050d`. The whole workspace passed on commit `cb81ba220a79d762690adcabe02b78e247d19099` (2,867 tests, 0 failed), which has the same code. Only documents, evidence and forecast data were added after it. It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with the time, before the answers were unmasked | Met | Comment of 13:38:16 UTC. The answers were unmasked at 13:38:20 |
| Every figure used stands in `figures.tsv` with its page and kind | Met | `check_figures.txt`: 2,365 figures, 0 failures. 250 of all figures in the table stand in pictures, and the script does not check those |
| All judged numbers are reported beside both rivals, the copy and every variant, misses first | Met | Comments on the bead, `docs/twin.md`, `e2e_rc_33_hydrogen_stack.txt` |
| The atoms close, and a second calculation without FORL agrees | Met | `test_plant_hydrogen_stack.txt`, see the next section |
| `docs/twin.md` states the outcome, and the level follows from the rule alone | Met | The section "The stack of a hydrogen plant in Detroit" |

## One change against the rule as first written

The bead asked for a check against NETL's own streams. As written it could never pass, because NETL lets no shift happen in the tubes. The comment of 13:35:53 UTC changed the check so that it takes all of NETL's assumptions. That was before the first calculation, and the answers were still masked.

## How well the two calculations agree

The second calculation uses NASA's gas data and SciPy, FORL uses FrankenSim's data (GRI-Mech 3.0). Their constants of the reforming reaction differ by 3.3%.

| | Largest difference |
|---|---|
| The posted forecast | below 1%, as the bead asks |
| Amounts, heats and flows | 0.6% |
| Shares of a gas | 0.25 points |
| Share of the fire's heat that comes from refinery gas | 1.0 point |
| Sums without heat or equilibrium | 4e-12 |

FrankenSim's own Gibbs solver finds the same gas as the two reactions within 0.5%.

## Numbers

| Root mean square miss, % | All thirty | Dry flow | Water | Carbon dioxide |
|---|---|---|---|---|
| FORL's chain, second calculation | 6.98 | 6.57 | 10.03 | 1.56 |
| FORL's chain, FORL | 6.99 | 6.62 | 10.01 | 1.57 |
| NETL's stack, scaled | 19.54 | 26.41 | 15.43 | 14.48 |
| EPA's factors | 32.57 | 31.99 | 8.30 | 45.72 |

| Variant of the chain | All thirty |
|---|---|
| 68% of the heat reaches the tubes, as in NETL's study | 20.3 |
| Pentane as the feed | 10.5 |
| 85, 87 and 91.5% recovery instead of 89% | 8.5, 7.6, 6.7 |
| Natural gas instead of refinery gas for the rest of the heat | 7.4 |
| Equilibrium at the outlet's temperature | 7.1 |
| Dry air | 6.9 |
| Hydrogen counted at 70 °F | 7.2 |

With all of NETL's assumptions the chain gives NETL's streams within 1.5%, and within 0.35% in the second calculation.

## Looked at after the answers were known

- **A second test in eight of the reports**, one to three days later: the chain misses those 24 numbers by 7.1%, NETL's stack by 20.4%, EPA's factors by 33.0%.
- **The laboratory against itself.** The two tests of a report differ by 6.1% once hydrogen and oxygen are made equal: 9.1% in flow, 5.0% in water, 1.6% in carbon dioxide.
- **A copy of the first test**, scaled for hydrogen and oxygen, misses the nine later ones by 7.2%. So does the chain.
- **Heat input**, printed for seven tests: within 1.3% in 2014 and 2016, 7 to 9% too high in the second tests of 2015 and 2021, 23% too high in the first test of 2015. That printed number does not fit the flow and oxygen of its own report.
- **The fuel's flue gas factor** comes out 3 to 4% above the seven printed ones.

## What this does not show

- **Why the water misses.** It comes out 4 to 11% too high in nine tests and 20% too low in the tenth.
- **What the plant fed and burned.** The reports do not say. The chain assumes natural gas, and a fuel sheet of 2021.
- **The furnace's share at Detroit.** It decides the result. The tests speak for a value near 48%: with 55% the chain misses by at least 11%, for any recovery between 75 and 89%.
- **Another hydrogen plant.** This is one.
- **A unit in FORL.** The chain stands in a test. No network runs it yet.
