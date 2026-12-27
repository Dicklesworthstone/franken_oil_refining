# Forecast for RC-33.83: propane and its compressors

Written after the rule `desc.md` (sha256 9b66387262ee5bd28df4a39e0b115f18366a252f6beed0071d3c0e1b3ad0498b, stamped 26 December 2026, 19:50:38 UTC) and before any power, efficiency, heat, enthalpy or outlet temperature in the three sets was read. Every single number of the forecast stands in `data/forecast.tsv`, sha256 2639e1a0d3850f23e597b1b3b56ed627272431e0cfd7951ada12777d26b9410a, 10319 states.

Programs: `split84.py` d578d2bfa534ee1f44bc10b7b044ee886b2c27b9445532b8e8804d40e5dcb2ae, `forecast84.py` 4a6dbb3129a584107c6cac30ad4210e881acd34b0b9f3c60b64d40e4f382c49d, `judge84.py` 0e7e3492d941ec004889b8f4e38e0375bd046542f89ecc0e2776fcee92c01a56.

## Efficiency: work without losses over electricity

| Set | States | FORL: mean (least to most) | Müller and others: mean (least to most) | 88% and a motor: mean (least to most) | one number: mean (least to most) |
|---|---|---|---|---|---|
| Aachen | 195 | 0.623 (0.586 to 0.643) | 0.617 (0.594 to 0.643) | 0.743 (0.725 to 0.762) | 0.619 (0.619 to 0.619) |
| Barcelona | 29 | 0.637 (0.617 to 0.642) | 0.622 (0.614 to 0.638) | 0.762 (0.756 to 0.773) | 0.619 (0.619 to 0.619) |
| The maker, 13 machines | 8785 | 0.565 (0.203 to 0.661) | 0.591 (0.463 to 0.675) | 0.765 (0.667 to 0.805) | 0.619 (0.619 to 0.619) |

## Electricity at the measured machines, kW

| Machine | Speed | States | FORL: mean (least to most) |
|---|---|---|---|
| Aachen | 50 Hz | 113 | 1.317 (0.924 to 1.752) |
| Aachen | 90 Hz | 82 | 2.379 (1.458 to 3.099) |
| Barcelona | many | 29 | 3.024 (2.440 to 4.341) |

Heat that Aachen's propane gives up, kW, in the 170 states with liquid behind the condenser: 5.262 (3.011 to 8.985).

## The maker's machines by ratio of the pressures

| Ratio | Points | FORL | Müller and others |
|---|---|---|---|
| 2 to 3 | 1019 | 0.625 (0.586 to 0.660) | 0.630 (0.584 to 0.671) |
| 3 to 5 | 2518 | 0.626 (0.553 to 0.661) | 0.628 (0.559 to 0.675) |
| 5 to 8 | 2583 | 0.590 (0.480 to 0.650) | 0.595 (0.463 to 0.675) |
| 8 to 12 | 1704 | 0.515 (0.422 to 0.609) | 0.552 (0.463 to 0.665) |
| 12 to 18 | 961 | 0.361 (0.203 to 0.477) | 0.508 (0.463 to 0.612) |

## What is expected

1. **Holds.** The propane's heat is a balance and tells more about the meters than about FORL. The middle uncertainty of the water's heat is 4.3 in 100 and that of the flow 1.4, both for two standard deviations, so about 2.3 in 100 of a root mean square come from the meters alone. A loss of heat from the condenser's shell would come on top.
2. **Holds.** Both describe the same pure substance. How near Peng and Robinson's equation comes for heat and work is what the judgment asks.
3. **Open, rather fails.** At high ratios FORL's law falls steeply, down to 0.20, and the paper itself says that a maker's polynomial for a hydrocarbon looks otherwise. Only 961 of 8785 points have a ratio above 12, so few points would carry most of that miss. The thirteen names stand for nine sizes: three of them sweep 0.475 l at every turn and three others 0.558 l.
4. **The height open, the shape open.** Nothing seen so far says to which side the two machines lie. If their converters take their share of the electricity, FORL foretells too little. The law's efficiency scatters by only 2 in 100 over Aachen's states: anything else that moves the machine by as much can hide the shape.
5. **Open.** One number cannot follow ratios from 2 to 17. The newer law is flatter at high ratios, and if the maker's machines are flat too, it wins.

Nothing of this expectation enters a judgment.
