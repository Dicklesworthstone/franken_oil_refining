# Forecast for the gas plant of Sun and others 2023 (RC-33.67)

Written after Tables 1 to 3 and the three feed rows of Table 4 were opened (02:48:54 UTC on 25 December 2026), and before any other number of Table 4, of Table A1 or of the text on the results was opened.

## Temperatures, °C

| Place | FORL | Rival without a column |
| --- | ---: | ---: |
| absorber top | 43.3 | 40.0 |
| absorber bottom | 48.6 | 40.0 |
| reabsorber top | 46.0 | 35.0 |
| reabsorber bottom | 51.7 | 40.0 |
| desorber top | 50.3 | 40.0 |
| desorber bottom | 119.5 | 91.7 |
| stabilizer top | 62.2 | 61.1 |
| stabilizer bottom | 199.1 | 194.8 |

## Products, t/h

| Product | FORL | Sharp cut |
| --- | ---: | ---: |
| dry gas | 20.39 | 19.65 |
| LPG | 47.84 | 47.48 |
| gasoline | 65.06 | 68.43 |
| rich oil | 20.39 | 18.12 |
| together | 153.677 | 153.677 |

The three feeds are 153.677 t/h together, so judgment 3 allows a root mean square miss of 3.074 t/h.

## Told

- Stabilized gasoline that goes round: 102.2 t/h. Reflux ratio 1.43. Reboilers: desorber 12.31 MW, stabilizer 20.86 MW. Its condenser 10.86 MW at 47.8 °C. Side coolers 0.55 and 0.50 MW.
- In the dry gas 2.94 mol% C3 to C6 (the table allows 3). In the LPG 1.87 mol% C1 and C2 (3 allowed).
- The rich gas weighs 40.77 kg/kmol. 33 substances and cuts, 46 in the reabsorber. 27 turns of the loop, largest gap of a substance 8.9e-10 of the feeds.

| Variant | absorber top, bottom | reabsorber top, bottom | desorber top, bottom | stabilizer top, bottom | dry gas, LPG, gasoline, rich oil |
| --- | --- | --- | --- | --- | --- |
| drum at 35 °C | 43.2, 46.6 | 45.9, 51.6 | 46.2, 118.1 | 62.2, 199.1 | 20.39, 47.83, 65.08, 20.38 |
| drum at 45 °C | 43.4, 50.6 | 46.0, 51.9 | 54.4, 121.0 | 62.2, 199.1 | 20.38, 47.86, 65.05, 20.40 |
| no side coolers | 43.7, 54.6 | 46.2, 52.2 | 50.0, 125.1 | 62.2, 199.2 | 20.36, 47.89, 65.01, 20.42 |
| all printed interaction coefficients | 43.4, 48.5 | 46.0, 51.8 | 50.6, 119.7 | 62.4, 199.1 | 20.39, 47.84, 65.06, 20.39 |
| boiling curves read as mass | 43.3, 48.6 | 46.0, 51.9 | 50.3, 119.5 | 62.2, 198.6 | 20.38, 47.84, 65.05, 20.41 |
| cuts of 6 K | 43.3, 48.6 | 46.0, 51.7 | 50.3, 119.5 | 62.2, 199.1 | 20.39, 47.84, 65.06, 20.39 |
| critical data of Riazi and Daubert | 43.4, 48.7 | 46.3, 52.0 | 50.4, 119.9 | 62.2, 200.3 | 20.37, 47.84, 65.03, 20.44 |
| pressures read as gauge | 43.4, 49.0 | 45.8, 51.7 | 50.9, 121.4 | 65.7, 204.6 | 20.28, 47.82, 65.22, 20.36 |
| Table 2's lean oil, 79.974 t/h | 43.3, 48.6 | 37.4, 44.6 | 50.3, 119.5 | 62.2, 199.1 | 18.66, 47.84, 65.06, 83.97 |

## Choices that the rule left open, made before the answers were opened

- **The desorber's limit.** Table 3 prints at most 0.7 mol% C1 and C2 in its bottoms, the text above it 7.0. Table 3's number is used. Nearly all C1 and C2 of the bottoms end in the LPG: at 0.7 that is 1.9 mol%, at 7.0 it would be about 16, where the same table allows 3. With 7.0 the prototype's desorber did not settle, so there is no variant for it.
- **The lean oil.** Table 2 prints 79.974 t/h, Table 4 18.118. Design 6 takes Table 4's. The other one is a variant.
- **The side coolers.** The paper prints no stages for them. A third and two thirds of 20 stages are not whole numbers: the liquid of the 7th and of the 13th stage from the top is cooled.
- **C5 to C6 in the LPG.** The table limits these two, the rule C5 and heavier. All cuts of the gasoline together make 0.0005 mol% of the LPG, so it is the same.
- **C3 to C4 in the gasoline.** Table 3 limits C3 and C4 to 1 mol%, the text C1 to C4. The table's is used.
- **Pressures** are read as absolute. The paper prints MPa without a word. Read as gauge they are a variant.

## What I expect

- No printed limit is out of reach, so design 9 does not apply.
- The rival's temperatures differ from FORL's by at most 11.7 K except at the bottom of the desorber (91.7 and 119.5 °C). FORL's bottoms there also hold the gasoline that goes round, and that boils higher.
- The two sets of product flows differ by at most 3.37 t/h. Judgment 3 can hardly tell them apart unless the plant's own numbers are close.
- A drum 5 K colder or warmer moves the desorber's top by up to 4.1 K, the absorber's bottom by 2.0, the desorber's bottom by 1.4, and the other five by at most 0.1.

## Programs

- `maoming.py` SHA-256 a2795a1e743069a7ed83762e5fa59450d7619eb075f64a32b96ea9490124f555
- `gasplant.py` SHA-256 879c224c7e43861e22859054ff071dc78dd7ddd7ad03a5ba776e9e32b419ec7f
- `columns2.py` SHA-256 4e802730e22066c7708173a05707c6902f7362d620b04c38cdaa79ab6594bee6
- `oils.py` SHA-256 5f7ba4c4e5379333c2f22380c775e691e0ba5a642dc5b00d9f4bdb2e485c689a
- `stages.py` SHA-256 38ce14af612d842c032dd583b38664244afd45170e1142fd70d9ba3d4a4ed042
- `constants.json` SHA-256 8b84214a7af0330b847667ce317f9960706b62afcd5b205d29d60db2b8b3cd99
