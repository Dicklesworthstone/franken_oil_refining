log:study
# RC-33.90, judged: the forecast failed

The rule was stamped at 20:27:09 UTC on 27 December 2026 and the forecast at 20:27:36, both by DigiCert and FreeTSA. The plant's product and uptake were read from 20:27:49. The library's results come from commit `e014a381e3bbab925bbb29e417d6a3b8cf152426`, on x86-64 and on aarch64.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 1. The product follows the gas, blind | 81.2 with less gas, 61.9 with more | 40 each | **fails** |
| 2. By as much and when, blind | it would have to be multiplied by 0.68 and 0.66; 34 minutes early, 6 late | 0.8 to 1.25, 6 minutes | **fails** |
| 3. Nearer than five guesses | one stirred tank misses by 47.0 and 39.8 | nearer by 5 than each | **fails** |
| 4. Nearer than solvent that only travels | 72.2 over both tests, the guess 64.0 | nearer by 5 | **fails** |
| 5. Less solvent, blind | 26.1, the best guess 34.6 | 40, and nearer by 5 than each | holds |
| 6. At rest, nine settings | 3.19, in the four blind ones 3.36; the same heat for each kilogram 2.09 | 8, and nearer by 1 than each of three guesses | **fails** |
| 7. The library | 4,009 rows, at most 1.0e-05 kg/s apart, on both processors | 2 units of the last digit | holds |
| 8. The refinery's day | the same bytes, `f1780db7…`, year `12d891b5…`, on both processors | the same | holds |

A miss is the root mean square of forecast less record, each about its own mean, in 100 parts of the record's own movement. Seen afterwards: with less gas FORL moves as far as the plant (0.97 times) and 34 minutes too early, with more gas 1.37 times as far and 6 minutes late.

"Amine plant with MEA, over time" gets level 2: a second calculation returns it, a real plant does not. None of eleven invented plants follows the real one through both gas tests, so no single cause is named. These three tests are now spent as blind judges.
