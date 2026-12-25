# Forecast for the two heaters of a naphtha hydrotreater, at Kaduna and in Detroit (RC-33.72)

Written after the rule was stamped (18:07:56 UTC on 25 December 2026, sha256 c4a0816f0cd506ee1af52c69084e3ba7959f97ee5ec4d2441338334902bce3db). Of the four Detroit reports only the oxygen and the chimney temperature of May 2017 have been read, and of Kaduna's tables only the temperatures, the pressure and the mass flow. From the test `naphtha_treater` on commit 716caff3eec94511a91813d138426ff316fab4ab of my trial line, usual hour, 54.0437 t/h of naphtha with 748.325 kg/m³ at 60 °F.

## The numbers that are judged

| Heater | Into the tubes, Gcal/t | Kaduna at 118.1 t/h, million kcal/h | Detroit, thousand Btu of gross heat fired for a barrel of charge |
| --- | ---: | ---: | ---: |
| Charge heater | 0.05458 | 6.4461 | 38.406 |
| Stripper's reboiler heater | 0.08931 | 10.5476 | 55.858 |
| Both | | | 94.264 |

- Judgment 1 takes the third column, judgment 2 the last one, each number for both tests of its heater.
- **Copies for judgment 3.** Kaduna's printed heats for a tonne, put behind the same chimneys, walls and air as FORL's, for a barrel of FORL's naphtha: it cannot be written down before those heats are opened. Taranto's fuel of 2005: 0.08120 Gcal of net heat for a tonne, which is 42.227 thousand Btu of gross heat for a barrel. Its net heat is divided by the net share of Detroit's gas, because the rule compares gross heats.
- Detroit's heat follows from the printed dry flow, the oxygen and the fuel factor (method 19), in 2018 from the printed heat input. A barrel is a barrel of the charge that the report prints. The means of the runs count.
- The report of 2022 prints no fuel factor in its tables, as far as its covered text shows. The factor that the same heater's report of May 2017 prints takes its place.
- The test program holds these formulas already. Only the printed numbers are missing in it.

## What I expect

- Judgment 1: open. FORL and the study both rest on an equation of state, but the reflux comes from Balikpapan and not from Kaduna.
- Judgment 2: I expect it to fail. The digits' count says that Detroit's charge heater burns more than its reboiler's, and FORL says the opposite. Detroit's unit also takes a coker's naphtha, whose olefins warm the bed and spare the charge heater, so there FORL should come out too high.
- Judgment 3: the second half hangs on the size alone. FORL's sum is 2.2 times Taranto's.

## Told, not judged

| Changed | Charge heater, Gcal/t | fired, thousand Btu a barrel | Reboiler's heater, Gcal/t | fired |
| --- | ---: | ---: | ---: | ---: |
| Hydrogen 50 m³ instead of 100 | 0.05346 | 37.621 | 0.08931 | 55.858 |
| Hydrogen 200 m³ | 0.05757 | 40.506 | 0.08931 | 55.858 |
| Reflux 0.10 instead of 0.180 | 0.05458 | 38.406 | 0.08038 | 50.273 |
| Reflux 0.30 | 0.05458 | 38.406 | 0.10265 | 64.202 |
| Kaduna's own pressure instead of 26 bar | 0.05500 | 38.702 | 0.08987 | 56.210 |
| A third of the feed is a coker's naphtha with 30% of olefins | 0.02555 | 17.980 | 0.08931 | 55.858 |

Those olefins give 124.1 kJ for a kilogram of feed, by 1-pentene's heat, and warm the bed by 41.2 K.

## A wrong sentence in the rule

The rule says that FORL refuses the equation of state beyond 26 bar and 620 K. It refuses only its boiling points and columns there. The heat of a mixture with given pressure it calculates up to 60 bar. The rule is followed as it was stamped, so the heats around the bed are taken at 26 bar, and Kaduna's own 33.3 kg/cm² is a told variant.

## What the rule left open, and what was taken before this forecast

- **The stripper's trays reach 90% of equilibrium.** The rule names no efficiency. O'Connell's law, which FORL's other columns use, asks for the liquid's viscosity, and the published records end below this column's temperatures. The same paper that lends the trays gives 90% in its abstract. That number was opened at 18:38:48 UTC, after the rule's stamp.
- The drum is as cold as the reactor's feed (39 °C) and stands under the bed's pressure. The naphtha is cooled to 39 °C before its exchanger.
- The stripper keeps one pressure from top to bottom, 15.031 bar, at which its bottoms have 237 °C. Its feed has 133 °C on its tray.
- The hydrogen that goes round is counted in the drum's gas. What dissolves is on top.
- The fires burn the gas that a laboratory found in Detroit, as in RC-33.66.
- The treater works on a copy of the naphtha in the day file. The reformer keeps the original.
- An exchanger's streams are followed in steps that are halved until a straight line fits within 0.002 K. At Kaduna's own pressure, a told variant, FrankenSim's search for phases has no answer inside one step of 1.25 K near 339 K. There the heat runs straight between the step's two exact ends.
- The second calculation in Python agrees over all 24 hours of the day file: 3,312 numbers, at most 3.0 in 10⁶ of a number and 0.0025 K apart.

## Seen although it should have stayed covered

- **Balikpapan:** my own search printed the design's top and bottom temperatures (98.00 and 233.00 °C) and four pressures (feed 15.43 and 13.81, top 14.30 and 13.46 kg/cm²), with the numbers that I was looking for. They set nothing and judge nothing: the stripper's pressure follows from Kaduna's bottoms alone.
- **Kaduna:** the temperature in the small table before the streams (40 °C) was opened with the pressure and the mass flow, though the rule names only those two. It is not used.
- The leaks that the rule itself names.

## Judgment 6, said before it is judged

The rule excuses the header's gas, the boilers, their steam and chimney, the steam account and the hydrogen that is sold. It forgets that the older heaters share one gas with two more, in whole micromoles. So their fuel, warmth, heat and flue gas move in the last count: by at most 12 J an hour, 7.4·10⁻¹¹ kg/s, and 7 in 10⁷ of the smallest fire's warmth. By the letter of the rule judgment 6 therefore fails, and it will be reported as failed.
