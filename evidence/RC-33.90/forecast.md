# RC-33.90: FORL's forecast for the amine plant at Mongstad, nine settings at rest and three tests

Written after the rule was stamped (sha256 `3ffed3f475b2248e984048f3c61fbd97e3f1fc8f5fb3a596847bba0478b75e08`, 27 December 2026, 20:27:09 UTC). No product of cases 2 to 10 and no curve of the plant's product or uptake has been read.

- **The numbers** stand in `amine_moves_forecast.tsv`, sha256 `18ae845014c8db1773af40780c2ca6ac5a8e86cde92874d69012a9566fd70209`: the CO₂ driven out and taken up in the ten settings, and for every quarter of a minute of the three tests. `amine_moves_reference.py --forecast` made it, the program that the rule names. It writes the same bytes on x86-64 and aarch64.
- **The exchanger has 421.6 kW/K** at 15.6 kg/s of solvent without its CO₂. That is the one number set on this plant, on case 1.

## At rest, kg/s of CO₂

| Case | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| FORL | 0.869 | 0.717 | 0.650 | 0.837 | 0.708 | 0.715 | 0.727 | 0.751 | 0.751 |
| Same heat for each kilogram | 0.878 | 0.741 | 0.666 | 0.850 | 0.763 | 0.742 | 0.741 | 0.739 | 0.746 |
| Same share of the CO₂ | 0.942 | 0.937 | 0.935 | 0.938 | 0.742 | 0.746 | 0.746 | 0.746 | 0.746 |

## Over time, kg/s of CO₂ driven out

| Test | At minute 0 | 30 | 60 | 90 | 120 | 180 | 240 | At the end | Movement |
|---|---|---|---|---|---|---|---|---|---|
| Less gas, 240 min | 0.839 | 0.758 | 0.722 | 0.711 | 0.719 | 0.708 | 0.718 | 0.718 | 0.036 |
| More gas, 400 min | 0.719 | 0.757 | 0.792 | 0.812 | 0.815 | 0.822 | 0.831 | 0.856 | 0.041 |
| Less solvent, 359 min | 0.746 | 0.758 | 0.767 | 0.769 | 0.735 | 0.736 | 0.744 | 0.745 | 0.013 |

Movement is the root mean square of the five-minute means about their own mean.

## What is expected, no part of the judgments
- **Judgment 1 may go either way.** FORL takes all of the CO₂ out of the gas in the first two tests, 99.3 to 100 in 100, because the reboiler gives much heat there for little gas. A real plant that left more in the gas would have a product that moves less than FORL's. In the third test FORL takes out 85 to 90.
- **Judgment 2 more likely fails than holds.** The size hangs on that same share, and the dead time that the paper's words mention has two digits of minutes. FORL's product begins to fall after about a quarter of an hour and has half of its way behind it after half an hour. I do not know how that compares.
- **Judgment 3 follows judgment 1** more or less: the five guesses miss FORL's own forecast by 41 to 122 in 100.
- **Judgment 4 more likely fails than holds.** Solvent that only travels misses FORL's own forecast by 13 and 24 in 100. FORL's chemistry has to be right to a few in 100 of the movement to show beside that.
- **Judgment 5 fails,** I think, and the meter will probably be too restless for it to count.
- **Judgment 6 fails, more likely than not.** Cases 6 to 10 gave about 0.75 kg/s, as the leaked sentence says. FORL is 6, 5 and 3 in 100 below that in the first three of them. The guess of the same heat for each kilogram is nearer there. In cases 2 to 5 FORL lies 1 to 3 in 100 below that guess, and I do not know which is right.
- **Judgments 7 and 8 hold.** The Rust plant gave this table on aarch64 in a trial, and the refinery's day kept its bytes there.
- So the row will most likely stand at level 2. That would say: the plant's slowness is calculated, and how well was measured.
