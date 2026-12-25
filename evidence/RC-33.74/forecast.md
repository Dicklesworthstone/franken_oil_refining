# RC-33.74: the power of real hydrogen compressors, foretold

Written on 25 December 2026, after the rule (sha256 ce268980bc16704a3f7aae6ae604acc27d0b7419b87a794e41e84114a7585aa6, stamped 21:42:15 UTC by DigiCert and 21:42:16 UTC by FreeTSA). No power of the article has been read. The settings that the rule names were opened between 21:42 and 21:46 UTC; `opened.log` lists each. The numbers come from the second calculation, which follows `dh = v dp / efficiency` with Peng and Robinson's gas. FORL's own way, over the entropy, has to give the same.

## Settings, as opened
- **The two compressors:** 250 to 1,450 psig, 27.5 MMscfd each, three steps. Dampers: 1.0% in the original calculation, 2.5% in the options. Assumptions of the options: 95% of the suction pressure, 105% of the discharge pressure, 3% safety.
- **Flows of the table, MMscfd:** 27.5 (no modification), 27.9, 29.4, 30.9, 31.4, 32.0, 39.6, 48.3, 58.0, 63.3.
- **Flows on the chart over suction pressure,** read off by pixels: 29.65 at 235.0 psig, 32.17 at 256.6 psig, 35.17 at 280.0 psig.
- **Flows on the chart over the dampers' loss:** 33.87 at 0%, 33.05 at 2.5%, 32.26 at 5%.
- **Oklahoma:** 134 and 132 MMft³/d, 112.5 and 114 °F, 1,721 to 1,962 and 1,724 to 1,961 psia, 92.242 mol% hydrogen. Turbine: 588 and 589 psig, 625 °F, 19.7 and 19.55 thousand lb/h, 28.5 inches of mercury of vacuum.
- **Gas plant:** 85.1 t/h, 33 °C, 0.34 to 1.26 MPa. Turbine: 46,180 kg/h, 3.6 MPa, 331 °C, 1 MPa behind.

## What the settings left open, and how FORL reads it
- The article prints no temperature. FORL takes its 311 K behind coolers, as the rule says.
- 95% and 105% are taken of the pressures as printed, above the atmosphere: 237.5 and 1,522.5 psig.
- The table's first row is the unmodified machine. By the rule it is the original design, without the options' assumptions. It counts as its own row if its power differs from the one in the text.
- The article says "95% of operating suction pressure", and 250 psig is the only suction pressure that it prints. The chart's middle point stands at 256.6 psig, which would be 95% of 270. So the maker may have calculated the options from another pressure. FORL keeps to the printed one, and tells what 256.5 psig would give.
- The chart's middle flow (32.17) fits the other chart at 5% loss (32.26), not at 2.5% (33.05). So the chart over suction pressure was probably drawn with 5%. By the rule FORL takes the options' 2.5%, and tells what 5% would give.
- The Oklahoma turbine's greatest flow is not printed. The flow of the hour counts as the greatest.

## Forecast: the table (judgments 1 and 3)
| Flow, MMscfd | FORL, 88%, hp | Rival, 0.74 polytropic, hp |
|---|---|---|
| 27.5, original | **2,939.33** | 3,604.35 |
| 27.9 | **3,430.66** | 4,220.96 |
| 29.4 | **3,615.10** | 4,447.90 |
| 30.9 | **3,799.54** | 4,674.83 |
| 31.4 | **3,861.03** | 4,750.47 |
| 32.0 | **3,934.80** | 4,841.25 |
| 39.6 | **4,869.32** | 5,991.04 |
| 48.3 | **5,939.09** | 7,307.26 |
| 58.0 | **7,131.83** | 8,774.76 |
| 63.3 | **7,783.53** | 9,576.59 |

Told: without the safety factor the options need 3 in 100 less. With 256.5 psig before the machine 30.9 MMscfd need 3,647.26 hp. With 5% in the dampers they need 4,133.58 hp. The unmodified machine with the options' assumptions needs 3,381.47 hp.

## Forecast: the suction pressure (judgment 2)
| Suction, psig | Flow, MMscfd | FORL, hp | With 5% in the dampers, hp (told) |
|---|---|---|---|
| 235.0 | 29.65 | **3,665.92** | 3,986.74 |
| 256.6 | 32.17 | **3,797.03** | 4,142.57 |
| 280.0 | 35.17 | **3,954.43** | 4,329.41 |

The power rises with the suction pressure.

Told, over the dampers' loss at 256.5 psig: 3,648.78 hp at 0%, 3,901.26 at 2.5%, 4,154.00 at 5%.

## Forecast: Oklahoma (judgment 4, and told)
| | 7:30 | 10:30 |
|---|---|---|
| Turbine by the law of RC-33.73, hp | **2,786.04** | **2,765.19** |
| Turbine with 73.9% of the ideal, hp (told) | 2,625.4 | 2,605.7 |
| Compressor with 0.74, hp (told) | 1,237.3 | 1,200.5 |
| Temperature behind it, °F (told) | 141.5 | 142.6 |

## Forecast: the gas plant (told)
- Compressor with 0.74: 2.50 MW in two casings with a drum at 311 K between them, 2.75 MW in one. Behind it 76.2 °C and 104.4 °C.
- Turbine by the law of RC-33.73: 2.63 MW, with 209.3 °C behind it.

## What is certain or likely before anything is opened
- **Judgment 4 fails.** The leaked efficiencies say that the turbine gives about 44% of its ideal power. The law gives it 78%. FORL's own compressor needs less than half of what the law's turbine gives.
- **The printed temperature behind the gas plant's machine has three digits,** so it is at least 100 °C. FORL's two casings with a cold drum give 76 °C and miss it by 24 K at least.
- **An option's name leaked a motor.** The option with 48.3 MMscfd has "refurbished 5,500 hp motors". FORL foretells 5,939 hp for it, 8 in 100 above that motor. So FORL is probably too high there, and by the same share in the other options.
