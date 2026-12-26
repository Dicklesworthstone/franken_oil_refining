# RC-33.80: two condensers of real power plants, written before a measured temperature or pressure of either is read

Rule: `desc.md`, sha256 `ccf7072be07df239e114126d347f8f4f6c7af49d05c244f3fe26d4661e4ca126`, stamped Dec 26 06:47:22 2026 GMT (DigiCert) and Dec 26 06:47:23.193 2026 GMT (FreeTSA).
Opened after that stamp: the lines of the five texts that the rule names as settings (`opened.log`), the table of the twelve condensers and the table of the Polish one also in the picture of their pages, and the drawing of the bundle. Still covered are every turning and outlet temperature, every coefficient, cleanliness and bundle factor of Humboldt Bay, and the pressures, steam temperatures and outlets of the Polish unit.
FORL's numbers come from the test `the_forecast` of `crates/forl-flowsheet/tests/condenser_service.rs`, sha256 `0de1cbe6a93f495bc295cfa6cbdc43422edb26695168a5e2f65ac51799d9dc8a`, with `src/condenser.rs` `a2ba805885262b93180db273215e6da95dd9864b84c5e7291f4d2c4ab2fbaf2d` and the settings in `figures.tsv` `1cf6268cc0521ee3dc8ea44316fea92a3b8a61d2a59cf76ddc7b75a92c7bce17`, run on a build host as commit `be6015bc970b7b7b7f0053e0beff544280ac9fc1`.
Table: `forecast.tsv`, sha256 `c25c10946fc8c3dfc8666e80c9a577e03994993aac7e051676d9bf05b9a97414`, 340 numbers. Judged are the numbers in it, not the rounded ones below.
The program that will judge: `judge81.py`, sha256 `b46c82897dc499d49fb2c6d6249d5a63cbb2e5c8d25a0286170d6df5aa6a9bf5`, with `condenser_service_reference.py` `aabbc351432ac3a26e350d1b5614bc841f60d375da62faa268deeea5e4c77d86`. It ran once on invented answers.
The second calculation finds all 340 numbers again: temperatures within 0.0026 K, coefficients and pressures within 0.023 in 100.

## The factor for service
Mean of each design: Gallatin 1 and 2 0.5605, Gallatin 3 and 4 0.5037, Shawnee 0.4547, Kingston 0.4165. Mean of the four: **0.48385**.
The laboratory's law gives a round bundle of half the Polish condenser's tubes 0.7434.

## Humboldt Bay, the first run
Rows above each group from the drawing (first pass, second pass): A 40.1 and 3.2, B 31.7 and 9.9, C 23.6 and 16.4, D 20.8 and 12.8.

| Tube | Water | **First pass, W/(m²·K)** | **Second pass** | Turning, °F | Outlet, °F | With the factor for service | With no factor |
|---|---|---|---|---|---|---|---|
| A1 | distilled, new | **3575** | **4696** | 93.07 | 111.19 | 2648, 3107 | 4125, 4988 |
| A2 | plant's, new | **3553** | **4675** | 92.97 | 111.25 | 2634, 3100 | 4096, 4964 |
| A3 | plant's, old | **3565** | **4691** | 92.80 | 111.10 | 2640, 3104 | 4113, 4983 |
| A4 | plant's, old | **3527** | **4642** | 93.33 | 111.53 | 2621, 3091 | 4060, 4925 |
| B1 | distilled, new | **3628** | **4531** | 92.89 | 110.53 | 2660, 3115 | 4160, 5025 |
| B2 | plant's, new | **3580** | **4485** | 93.14 | 110.88 | 2634, 3100 | 4096, 4964 |
| B3 | plant's, old | **3580** | **4485** | 93.14 | 110.88 | 2634, 3100 | 4096, 4964 |
| B4 | plant's, old | **3580** | **4485** | 93.14 | 110.88 | 2634, 3100 | 4096, 4964 |
| C1 | distilled, new | **3652** | **4445** | 93.28 | 110.60 | 2654, 3111 | 4143, 5007 |
| C2 | plant's, new | **3615** | **4414** | 93.37 | 110.80 | 2634, 3100 | 4096, 4964 |
| C4 | plant's, old | **3602** | **4401** | 93.54 | 110.95 | 2628, 3095 | 4078, 4944 |
| D1 | distilled, new | **3655** | **4472** | 93.56 | 110.87 | 2648, 3107 | 4125, 4988 |
| D2 | plant's, new | **3618** | **4440** | 93.64 | 111.08 | 2628, 3095 | 4078, 4944 |
| D3 | plant's, old | **3618** | **4440** | 93.64 | 111.08 | 2628, 3095 | 4078, 4944 |
| D4 | plant's, old | **3631** | **4454** | 93.47 | 110.93 | 2634, 3100 | 4096, 4964 |

Judged are the new tubes, 1 and 2. In the report's unit FORL's coefficients for them lie between 626 and 827 Btu/(h·ft²·°F).

## The Polish unit
Heat of each kilogram of steam from the rated state: 2257.0 kJ.

| Power, MW | **Coefficient, W/(m²·K)** | **Steam, kPa** | Steam, °C | Water's outlet, °C | Laboratory's factor: coefficient | its pressure, kPa |
|---|---|---|---|---|---|---|
| 140 | **2758** | **1.918** | 16.84 | 13.40 | 3577 | 1.777 |
| 160 | **2828** | **2.303** | 19.75 | 16.05 | 3695 | 2.121 |
| 180 | **2732** | **2.296** | 19.70 | 15.37 | 3577 | 2.085 |
| 200 | **2703** | **2.521** | 21.21 | 16.33 | 3551 | 2.262 |
| 225 | **2730** | **3.071** | 24.47 | 19.02 | 3607 | 2.723 |

Told beside it, over the five loads against the numbers in bold:
- With a metal of 45 W/(m·K): coefficient -3.6 to -3.4 in 100, pressure +0.024 to +0.056 kPa.
- With a little dirt, as the maker of Almería's condenser allows: coefficient -4.8 to -4.6 in 100, pressure +0.033 to +0.076 kPa.
- With the factor of Gallatin 1 and 2: coefficient +10.3 to +11.0 in 100, pressure -0.148 to -0.059 kPa.
- With the factor of Gallatin 3 and 4: coefficient +2.8 to +3.0 in 100, pressure -0.044 to -0.018 kPa.
- With the factor of Shawnee: coefficient -4.5 to -4.3 in 100, pressure +0.030 to +0.075 kPa.
- With the factor of Kingston: coefficient -10.8 to -10.3 in 100, pressure +0.077 to +0.194 kPa.

## Almería's 54 points with the factor for service
These answers have been known since 23 December, so this is no forecast and judges nothing. The water's outlet misses by 2.17 K (+1.98 on average). With the laboratory's factor it was 2.55 K (2.56 K in FORL's own run), with the handbook's number 2.43 K.

## Known before, and what went other than the rule says
- **One setting stayed covered.** The rule lists line 261 of the text on Humboldt Bay as a setting. Read covered, it repeats the mean bundle factor, which is an answer. It was not opened. The other line of that pair, 262, gives the range of the inlet's temperature.
- **The drawing** was measured at 300 dots to an inch, by the four dots of each group. FORL's rows follow from it and from nothing else.
- **The brass.** The rule takes the conductivity that the Copper Development Association prints. Its page refuses a program (403). The number comes from a maker's data sheet that prints the same one, 64.0 Btu·ft/(h·ft²·°F) or 110.8 W/(m·K). Another list prints 110.
- **The invented condenser of the rule** (30 by 28 mm, 9 m, two passes, about 8,000 kg/s) turned out to have the real one's tubes, length, passes and flow, and 12,000 instead of 6,878 tubes to a pass. No answer went into it. But I may have met this unit before, so I cannot call the choice of those sizes a coincidence.
- The tube area printed above Humboldt Bay's table lies 0.07 in 100 below length × circumference, so it is the surface of a pass, as the rule provides. The report prints the length twice, 24.25 ft and 7.7 m. Only the first agrees with the printed surface and number of tubes, so it was taken.
- The Polish condenser's tubes have 2.2 in 100 more surface than its table prints. The rule takes the tubes.
- Digits that the covers show: all eight new tubes leave at 100 °F or more and none is there when it turns. FORL has them turn at 92.9 to 93.6 °F and leave at 110.5 to 111.2 °F. With the factor for service they would leave above 100 °F too. So this decides nothing.
- The order of the places is known to go against FORL. The report says that group A does best and D worst. FORL's law of rows puts them in the order DCBA in the first pass and ABDC in the second. The size of the miss is open.
- The Polish authors' formula errs by less than 10 in 100 at every load. The signs of its errors show through the covers: one sign at the second load, the other at the four others.
- Nothing in the law, the settings or the rule's choices was changed after the settings were opened. Written 2026-12-26 07:07 UTC.
