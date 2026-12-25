# RC-33.73: the power of four steam turbines, foretold

Written on 25 December 2026, after the rule (sha256 0e6c88356c81ab855e1a32d71ca7b5bd26f3221a7c1a0a51ebda1ccc9e0048aa, stamped 20:15:53 UTC by DigiCert and 20:15:54 UTC by FreeTSA). No power and no efficiency of the four machines has been read. The cells that the rule names as settings were opened between 20:16 and 20:17 UTC; `opened.log` lists each.

## Settings, as opened
| Machine | Steam in front | Flow | Pressure behind |
|---|---|---|---|
| Taranto, P7515 D, no condenser | 61.2 bar, 482 °C | 99 t/h at most | 15.2 ate |
| Taranto, P7515 A/B/C, one tap and a condenser | 61.2 bar, 482 °C | 80 t/h in, 60 at the tap, 65 to the condenser, each at most | 14 ate, 50 mbar |
| Mill, back-pressure turbine | 6,566 kPa, 479.4 °C | 22.51 kg/s | 129 kPa |
| Mill, condensing turbine | 6,566 kPa, 479.4 °C | 28.14 kg/s | 14 kPa |

The mill's back-pressure turbine has a nominal power of 15 MW, and both generators have an efficiency of 96%. Taranto's mains stand at 60, 14.8 and 4.5 bar. The three flows of the machine with a tap do not add up (60 and 65 are more than 80), so by the rule 65 t/h go to the condenser and 15 to the tap.

## Forecast
| Power | FORL, MW | 73.9% for all, MW |
|---|---|---|
| Taranto, P7515 D, nominal | **8.07** | 7.81 |
| Taranto, P7515 A/B/C, nominal | **20.11** | 19.25 |
| Mill, generator of the back-pressure turbine | **15.26** | 13.93 |
| Mill, generator of the condensing turbine | **26.67** | 23.60 |

Unrounded: 8.0724, 20.1054, 15.2644, 26.6673 and 7.8105, 19.2469, 13.9272, 23.5982.

## What is certain before anything is opened
- **Judgment 2 fails.** The mill's back-pressure turbine gives a power of one digit before the point, so less than 10 MW. FORL foretells 15.26 and misses by at least 52 in 100, and the root mean square of the two is at least 37 where 10 are allowed.
- **Judgment 3 will very likely fail too,** because the one number for all misses this machine by less (at least 39 in 100).
- So the turbine can reach level 2 at most, if judgments 1 and 5 hold.
- **The paper's own reason does not carry this far.** It says that the turbine's efficiency is low because it runs at part load. By the law, 21.4 kg/s would already give its nominal 15 MW, and the paper lets 22.5 flow through it. The law gives less than 10 MW with this steam only for a machine of more than 54 MW. Steam that could give 19.6 MW without friction gives at most 53% of that here. Whether the flow, the nominal power or the machine is the odd one cannot be told from what is open.

## What was known beside the rule
- The search summary that the rule names also listed three steam mains of a plant that it did not name: 60.0 bar and 475 °C, 14.8 bar and 322 °C, 4.5 bar and 235 °C. The pressures show that they are Taranto's. So the temperatures of Taranto's mains, which are only told beside FORL's, are known.
- Behind the machine without a condenser FORL finds 322.1 °C, and at the tap 313.8 °C. Both were calculated after that summary had been read, from the settings alone.
