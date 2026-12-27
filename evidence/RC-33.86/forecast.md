# RC-33.86: FORL's forecast for the pressure of a 160 MW boiler over five runs

Written after the rule was stamped (sha256 `7cbc8e1d6b9c5ccfee3cfc7a192c7043dcefcd9d81e2ba85686d7c94da063225`, 27 December 2026, 03:58:26 UTC). No pressure of these five runs and no steam flow of the fuel runs has been read.

- **The numbers** stand in `forecast.tsv`, sha256 `b1e36a4d5e8aa6a3817ea35b74a6a3f0ff45e011bfcacf852f111e5e7330f41b`: for each run and each 10 s the pressure and the steam flow, by FORL's law, by FORL with the printed 300 °C, and by the three guesses. `forecast87.py` made them, the program that the rule names.
- **Feed water enters at 240.77 °C.** That is the one number set on this plant, on the run that was given up.

| Run | FORL: lowest and highest, kg/cm² | Movement, kg/cm² | With the printed 300 °C | Without steel | At once |
|---|---|---|---|---|---|
| Fire, low load | 99.91 to 118.21 | 4.760 | 3.775 | 7.742 | 23.510 |
| Fire, high load | 117.12 to 132.20 | 3.821 | 2.872 | 5.751 | 11.757 |
| Feed water, high load | 123.73 to 126.36 | 0.647 | 0.059 | 0.956 | 2.541 |
| Valve, low load | 105.26 to 115.80 | 2.678 | 2.386 | 4.359 | 11.815 |
| Valve, high load | 131.34 to 139.20 | 2.110 | 1.889 | 3.143 | 6.167 |

Movement is the root mean square of the pressure about its mean.

## What is expected, no part of the judgments
- **FORL will move more than the plant in the fuel runs.** The fitted model that I remember says a tenth more, and the words of the 1998 report point the same way: its best fit wants more steel than the drawings give. Judgment 1 may go either way. Judgment 2 holds more likely than not.
- **Judgment 3 holds.**
- **Judgment 4 may go either way.** With FORL's law as the truth, noise alone would cost 33 to 58 in 100, and the limit is 60.
- **Judgment 5 holds.** Its answer lies in the settings, though nobody has worked it out.
- **Judgment 6 is open.** It hangs on whether the figures show the steam meter as it was or corrected.
- **Judgments 7 and 8 hold.** For 7, a first run on aarch64 agrees with the forecast to 1 part in 10⁷.
- With the printed 300 °C, FORL would move less than the remembered model by about a tenth in the fuel runs. If the plant lies there, setting the one number has made the forecast of the fire worse, and the text will say so.
