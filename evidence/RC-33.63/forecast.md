# Forecast for RC-33.63, written before any answer was opened

It follows the rule stamped at 22:23:46 UTC on 24 December 2026 (SHA-256 4bca556810e7c0a943b8bfa761e8d34592c040f18f4842d9512660dd8f6d0649).

## What has been opened since the rule
- Gothenburg: everything. N = 0.5528.
- Suez: rates and inlet temperatures of all streams, the crude's temperature before and after the desalter (125 and 122 °C) and before and after the drum (155 and 149 °C), the vapor at the drum (14,452 of 255,492 kg/h), and the arrangement, drawn with every temperature covered.
- South Africa: heat capacity rates, the first inlet of every stream, the inlet of light gas oil at 10-E-02 (211.6 °C, after two reboilers), the change at the desalter (0 K; the temperature itself stays covered), and the arrangement.
- Still covered: every heater inlet, every hot outlet, every load, and the crude's temperatures between exchangers but for the four above.

## Choices that the rule left open, made now
- Gothenburg's light and heavy gas oil and its two residues meet the crude twice. The thesis names nothing that they warm in between, so they enter the second exchanger as calculated. The circulating middle reflux warms a reboiler before E-105 C, so it enters there as printed.
- Suez prints no shares for its splits (three ways, two ways, three ways), so they are equal.
- The Suez paper prints the crude's temperature behind the drum in its text and not in the drawings. It is used for both modes.
- The South African unit has two fired heaters, the first before the preflash column and the second behind it. **The first one judges.** The second is told.
- For the rival "same share", the crude's rate is one mean for each part between two vessels.

## The forecast
| | heater's inlet, °C | Gothenburg's own | same distance | same share | the most |
|---|---|---|---|---|---|
| Suez, without stabilizer | 165.4 | 191.0 | 197.5 | 165.7 | 270.5 |
| Suez, with stabilizer | 165.6 | 191.0 | 197.5 | 165.9 | 270.8 |
| South Africa, first heater | 204.6 | 191.0 | 245.5 | 192.1 | 296.4 |
| South Africa, second heater (told) | 245.4 | | | | |

The heat of each exchanger stands in `forecast_numbers.txt`, whose SHA-256 is written below.

## What I expect, and why
- **Both forecasts for Suez will probably fail, and be too low.** The rule's train gives the crude about 65 °C before the desalter and about 97 °C before the drum. The plant prints 125 and 155 °C there. The rule asked for these temperatures only for their differences, but they show that Suez recovers far more heat than N = 0.55 allows.
- One reason is likely to be the crude's heat capacity. Suez prints 0.942 kcal/(kg K), a mean over the whole way to the heater's outlet, boiling included. The oils in the same table have 0.55 to 0.74. With the residue's 0.626 the same train gives 202.5 °C. This is told and does not judge.
- Suez's two modes differ in this calculation only by 0.942 against 0.940. They are one test and not two.
- Gothenburg's own readings contradict one another: the crude leaves E-105 C with 190 °C and enters the next exchangers with 153 °C, and across the desalter it seems to gain 12 K. N rests on them.

forecast_numbers.txt: SHA-256 4de604925b51783b89224ed21ad35aecb383249cca84e98a815dfef08bd1cdff
