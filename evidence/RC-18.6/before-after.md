## Refinery-years per core-hour

| Plant | Before, run 1 to 3 | After, run 1 to 3 | Factor of the means |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 81.0, 81.1, 80.9 | 141.3, 139.0, 142.0 | 1.74 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 58.5, 58.4, 58.4 | 103.8, 104.2, 102.7 | 1.77 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 58.7, 58.7, 58.5 | 103.9, 104.3, 104.3 | 1.78 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 35.2, 35.2, 35.3 | 63.8, 63.1, 63.9 | 1.81 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 37.7, 36.7, 38.0 | 67.6, 66.0, 67.8 | 1.79 |
| 180 components, 14 + 6 units, 60 tanks, month 1, every unit sees every cut | 25.8, 25.7, 25.8 | 50.9, 50.9, 50.9 | 1.98 |

## Where the hour goes: 180 components, 14 + 6 units, 60 tanks, month 1

Mean of the three runs. A cause is timed by doing its work once more, outside the hour.

| Cause | Before, µs | Share | After, µs | Share |
| --- | --- | --- | --- | --- |
| receipts of the units' splits | 2429 | 35.2% | 506 | 13.2% |
| receipts into tanks | 923 | 13.4% | 728 | 19.0% |
| units DRUM | 664 | 9.6% | 663 | 17.3% |
| audits of the units | 546 | 7.9% | 201 | 5.2% |
| units SPLIT | 540 | 7.8% | 532 | 13.8% |
| digests of the units' streams | 349 | 5.1% | 347 | 9.0% |
| records of the hour | 321 | 4.6% | 81 | 2.1% |
| draws from tanks | 187 | 2.7% | 185 | 4.8% |
| units HCU | 176 | 2.6% | 173 | 4.5% |
| units CUT | 164 | 2.4% | 157 | 4.1% |
| balance of the whole site | 121 | 1.8% | 120 | 3.1% |
| heat of the charges | 19 | 0.3% | 18 | 0.5% |
| balance of the process | 14 | 0.2% | 14 | 0.4% |
| elements of the units' streams | 12 | 0.2% | 13 | 0.3% |
| units BUFFER | 1 | 0.0% | 1 | 0.0% |
| **named** | 6466 | **93.7%** | 3740 | **97.3%** |
| **the hour** | 6898 |  | 3841 |  |

## Where the hour goes: 180 components, 31 + 6 units, 60 tanks, month 1

Mean of the three runs. A cause is timed by doing its work once more, outside the hour.

| Cause | Before, µs | Share | After, µs | Share |
| --- | --- | --- | --- | --- |
| receipts of the units' splits | 4217 | 36.8% | 900 | 14.5% |
| receipts into tanks | 1773 | 15.5% | 1385 | 22.2% |
| units SPLIT | 1389 | 12.1% | 1365 | 21.9% |
| audits of the units | 943 | 8.2% | 302 | 4.8% |
| units DRUM | 665 | 5.8% | 662 | 10.6% |
| digests of the units' streams | 646 | 5.6% | 638 | 10.3% |
| records of the hour | 329 | 2.9% | 89 | 1.4% |
| draws from tanks | 188 | 1.6% | 184 | 3.0% |
| units HCU | 180 | 1.6% | 173 | 2.8% |
| units CUT | 166 | 1.4% | 157 | 2.5% |
| balance of the whole site | 126 | 1.1% | 121 | 1.9% |
| balance of the process | 24 | 0.2% | 23 | 0.4% |
| elements of the units' streams | 23 | 0.2% | 22 | 0.4% |
| heat of the charges | 19 | 0.2% | 18 | 0.3% |
| units BUFFER | 1 | 0.0% | 1 | 0.0% |
| **named** | 10687 | **93.3%** | 6037 | **97.0%** |
| **the hour** | 11449 |  | 6224 |  |
