log:study
# RC-33.63, judged

Rule stamped at 22:23:46 UTC on 24 December 2026, first forecast at 22:30:39, amendment 1 with the second forecast at 22:32:14, each by DigiCert and by FreeTSA. All of it ran on commit `d41e135f8128b52195460a7d0051cf5e8be6da13`.

| Judgment | Foretold | Printed | Allowed | |
|---|---|---|---|---|
| 1. Suez without stabilizer, heater's inlet | 165.4 °C | 253 °C | 15 K | **FAILS by 87.6 K.** Rivals miss by 62.0, 55.5 and 87.3 K, all closer than the law |
| 2. Suez with stabilizer | 165.6 °C | 253 °C | 15 K | **FAILS.** One test with 1, since the inputs differ in one digit |
| 3. South Africa, first heater, first law | 204.6 °C | 223.9 °C | 15 K | **FAILS by 19.3 K.** Rivals miss by 32.9, 21.6 and 31.8 K |
| 4. Heat of each exchanger, first law, Suez | 38.3 in 100 | | 40 | HOLDS. Equal heats: 44.7 |
| 4. The same, South Africa | 49.2 in 100 | | 40 | **FAILS.** Equal heats: 62.4 |
| Amendment 1: South Africa, second law | 242.8 °C | 223.9 °C | 15 K | **FAILS by 18.9 K.** Rivals miss by 29.1, 77.1, 22.8 and 19.3 K, all beaten |
| Amendment 1: heat of each exchanger | 44.1 in 100 | | 40 | **FAILS.** Equal heats: 63.2 |
| 5. FORL's refinery: heat | every joule that a hot stream loses is in the crude | | 0 J | HOLDS |
| 5. No exchanger lets heat run from cold to hot | 528 comparisons over 24 hours | | none | HOLDS |
| 5. Second calculation | largest gap 0.0034 K in 528 temperatures of the day, 1e-8 K in 140 of the three plants | | 0.01 K | HOLDS |

**Level 1**, as the rule and its amendment say for this case. FORL's refinery uses the second law all the same, with both misses written beside it.

## Told, not judged
- FORL's crude comes to its heater at 239.6 °C, and the desalter stands at 129.0 °C. The tower of RC-33.5 has 221 and 145 °C.
- The crude's heater gives 70.1 MW instead of 153.9, the vacuum tower's 18.5 instead of 105.3. That spares at least 12.3 t/h of methane, if no heat went up a stack.
- The second law follows the crude through the first eight exchangers in South Africa within 8.5 K. The ninth, 10-E-21, passes 1.86 MW and the law gives it 12.6.
- The South African thesis prints 223.9 °C before the first heater in the table that the rule names, and 244 °C in its running text. Against the text the second law would have missed by 1.2 K. The table judges.
- The second heater there: 260.5 °C foretold, 264.6 printed. With Suez's number Gothenburg's crude would leave with 232.7 °C, where 191.0 are printed.

## Corrections
1. **Amendment 1 explains Suez's 0.942 kcal/(kg K) wrongly.** It says that this number holds up to the heater's outlet, boiling included. The paper's own table contradicts that: it prints 53.95 MMkcal/h for the crude from 25 to 349 °C, which is 0.652. So the table contradicts itself. The forecast does not depend on the sentence: the second law takes the crude's heat from what the hot streams lose.
2. **"Most of them near 1.4" is too much.** Of Suez's ten exchangers five lie between 1.38 and 1.55. The others have 0.53, 0.65, 1.13, 1.86 and 2.22.
3. **One rival can be counted in two ways, and the rule does not say which.** "The hottest stream" was taken to be the refinery's, 366 °C, as in the stamped programs. It meets the crude behind the preflash column. With the hottest stream of the first train, 340.6 °C, that rival gives 220.1 °C under the first law, only 3.8 K off, and 275.6 °C under the second. No verdict changes, but under the first law it would have been a rival that comes close.
4. **The vacuum tower's light pumparound is left out of FORL's train**, although design 4 names it. In FORL's model it is a condenser: a heat without a flow, so nothing is there that could warm crude.
5. Design 4 says "with Gothenburg's N". Amendment 1 replaced that by Suez's.
6. **All three rivals beat the first law at Suez.** Amendment 1 names two. The third, the same share of the most heat, is closer by 0.3 K.
7. **The state file's limit for the two heats of a tower** was 1 in 100 of what its heater gives. A heater gives far less now. The limit is still counted on the heat that warms the feed from cold, as when it was set. The largest gap is 0.14 in 100 of that.
