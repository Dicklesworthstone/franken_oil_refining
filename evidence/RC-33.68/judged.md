log:study
# RC-33.68, judged

Rule stamped at 05:47:32 UTC (DigiCert) and 05:47:33 (FreeTSA) on 25 December 2026. The results below come from commit `d029c735d40d2a64b5af7134a9965a49ba21f07a`.

**Two of the six judgments failed on their first run, 2 and 3.** The unit did not go on until both causes were found, as the rule asks. The first results stand beside those after the repair.

| Judgment | First run | After the repair | Allowed | |
|---|---|---|---|---|
| 1. The refinery's books, usual hour and 24 hours | Every element to the count, 0 J | The same: 5,208 balances of elements, 744 of energy | To the count, 0 J | HOLDS |
| 2. Second calculation: temperatures | **0.0633 K** | 5.4e-07 K | 0.01 K | **FAILED FIRST**, holds now |
| 2. The same: flows, substances, heats | 4.7e-05 | 1.7e-07 | 1e-4 | HOLDS |
| 3. Mass and heat of each stage, drum and cooler | **5.3e-09** | 4.3e-12 over 8,736 balances | 1e-9 | **FAILED FIRST**, holds now |
| 4. The four limits | Within 1e-6 | Within 1e-6 | 1e-6 | HOLDS |
| 5. The older day's numbers | None of 174,216 moved | None of 174,216 moved | None | HOLDS |
| 6. Time for the 24 hours | Not measured | 1.04 times the older program's | 1.25 times | HOLDS |

**The row "Gas plant" stays at level 1.** Nothing in this bead was held against a real plant.

## Why two failed
1. **The loop stopped too early (3).** It ended when no flow moved by more than 1 part in 10^9 of all that comes to the plant. The remainders of many substances add up, and a rare one such as 1-pentene was still moving by 2 parts in 10^7 of itself. Now each substance is measured against what comes of it, and the loop ends at 1 part in 10^10.
2. **The second calculation did not know where a law ends (2).** FORL gives a cut denser than water the heat of one as dense as water, because the oils behind that law end there. The Python carried the law on. It now ends where FORL's does. Nothing in FORL changed for this one, so it says nothing about which of the two is nearer to a real oil.

The day's checker also holds every substance inside the plant to 1 part in 10^9 of what comes of it. That limit is not in the rule. It failed at first with 4.9e-07 and 6.4e-07, from the first cause, and now stands at 1.1e-10 and 4.8e-10.

## Known before
The rule says it: the prototype's numbers and the usual hour had been seen, and a first day had been checked at 05:42 with the result that not every check passed. Which checks failed was read after the stamp.

## Told, not judged
| Usual hour | |
|---|---|
| Dry gas, LPG, gasoline | 21.8, 50.6 and 97.5 t/h |
| Gasoline vapor in the dry gas | 2.0 t/h |
| Propane and propylene kept, butane and butenes kept | 95.7% and 97.3% |
| Hydrogen sulfide in dry gas and LPG | 1,574 and 1,739 kg/h |
| Gasoline that goes round, oil that washes | 85.4 and 24.6 t/h |
| Reflux for each kilogram of LPG | 1.94 |
| Reboilers of desorber and stabilizer | 13.0 and 22.6 MW |

- **Beside the American plant's dry gas,** whose analysis had been seen before: 1.0 mol% of propylene and 0.3 of propane there, 1.6 and 0.1 in the first hour of FORL's day. A quarter of the gas there is nitrogen and carbon oxides, which FORL's cracker does not put into its gas, so the two are no fair pair.

## Correction
The rule says that no unread source is known for what a real gas plant loses into its dry gas. That was wrong. The thesis of ENAP's refinery at Bío Bío, which this bead cites for its arrangement, shows the fuel gas of an operating day in a chart, beside temperatures and flows. It was looked at with every digit covered while this bead was written. Its numbers were opened at 07:05 UTC, after this bead's judgments stood, and RC-33.69 judges FORL's towers with them.
