# RC-33.50: a crude tower as a unit of the network, on a real crude

FORL's crude tower works with slices of a boiling curve, and its network with molecules and elements. `crude_tower` in forl-flowsheet stands between the two: it says in which slices each component boils, and each component leaves with the products as its slices do. The crude is Leona from Venezuela, whose assay of 1997 prints families for its naphthas and elements for its heavier cuts. **All checks of the bead hold. They show that the books and the sums are right, not that a plant would make these products,** so the unit stands at level 1.

Recorded on 2026-12-24 (UTC) on an aarch64 Mac, on a clean clone of commit `e0865acc03e789b3edab1fa0639080c144a85c41`. The whole workspace passed on x86-64 Linux on `fec6d95`, which has the same code of this bead (3,097 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before the kernel existed, and the text says what had been seen | Met: 07:16:44 UTC. Leona's figures and a throwaway run of the library's tower on it had been seen, and the bead says so. One judgment was changed at 07:17:58, before anything of it was calculated: see below | The bead's description and first comment |
| Every element closes to the count, and the kernel returns the library's tower on the plant's own crude to one part in a million | Met: carbon, hydrogen, sulfur, nitrogen and oxygen are equal, and the products differ by 3.0·10^-14 of the crude | `test_crude_network.txt` (`every_element_and_all_heat_closes`, `it_is_the_library_s_tower`) |
| A second calculation that shares no code with FORL gives the same trays and products, and the largest differences are stated | Met: 4.9·10^-9 K on 61 stages where 0.1 is allowed, and 3.2·10^-6 of a component where 0.001 is | `second.txt`, `log.jsonl`, `test_crude_network.txt` (`second_calculation`) |
| The two heat laws and the hydrogen check follow the rule. A failure is reported as a failure | Met, and both hold: −1.79% where 5% is allowed, and 0.225 points of hydrogen where 0.5 is | `test_crude_network.txt` (`heat_laws`, `hydrogen`) |
| The kernel refuses the four cases that the bead names | Met: an unknown component, a trace, steam that does not fit, and shares that do not add up to one. It also refuses a crude with nothing in one of its slices | `test_crude_network.txt` (`it_refuses_what_it_cannot_run`) |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say at what level the unit stands and what is assumed | Met: level 1 | `docs/twin.md`, "A real crude in the network's components"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

637.5 t/h of Leona at the plant's cut points, trays, steam and pumparounds:

| Product | t/h |
|---|---|
| Gas | 18.51 |
| Naphtha | 45.64 |
| Kerosene | 47.14 |
| Light diesel | 26.92 |
| Diesel | 63.03 |
| Gas oil | 20.13 |
| Residue | 416.12 |

- **Hydrogen of the lumps** against the assay's own, for its three naphthas: 15.42 for 15.20 wt%, 13.88 for 13.91, 13.59 for 13.77.
- **Moved by the network's phases:** 834.6 kg/h of butane that the tower leaves in its liquids goes with the gas, because the network knows butane only as a gas. No heavy cut had to be moved out of the gas.

## Changes to what was planned

- **Judgment 4** asked for warming the crude from 25 to 200 °C. The network's liquid records of the lumps end at 380 K, which I had not looked up. It became 30 to 100 °C, and the 5% stayed. The change was posted on the bead before either number was calculated.
- **Rounding.** The bead's text gives what rounding leaves over to the residue. The code gives it to the product that takes most of the component, so that no product gets a trace of something that does not boil there. The books close either way.
- **Reflux.** The bead guessed that Leona's reflux ratio falls to about half of the plant's. Calculated it is 1.63 against 2.53, about two thirds.

## What this does not show

- **What a plant makes of Leona.** No source was found that prints a crude's analysis together with the composition of its tower's products. The assay and a first run had been seen before the rule was written, so nothing here is a forecast.
- **A tower set for this crude.** The pumparounds take out what they take out at the plant, on its own crude.
- **How the lumps really boil.** Their boiling ranges come from RC-33.49, which puts 8.6 to 17.3 in 100 of a naphtha's weight at a wrong carbon number.
- **Hydrogen in the residue.** The assay prints none for the heaviest third of the crude. It comes from a law of the National Bureau of Standards of 1929.
- **Water, salt and metals in the crude,** a desalter, a furnace and a preheat train of its own.
