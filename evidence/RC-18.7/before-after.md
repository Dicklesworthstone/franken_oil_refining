## Refinery-years per core-hour

| Plant | Before, run 1 to 3 | After, run 1 to 3 | Factor of the means |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 141.3, 139.0, 142.0 | 195.1, 190.7, 196.3 | 1.38 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 103.8, 104.2, 102.7 | 143.7, 143.7, 143.9 | 1.39 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 103.9, 104.3, 104.3 | 144.1, 143.9, 144.4 | 1.38 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 63.8, 63.1, 63.9 | 89.9, 87.7, 89.5 | 1.40 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 67.6, 66.0, 67.8 | 91.8, 89.7, 93.3 | 1.36 |
| 180 components, 14 + 6 units, 60 tanks, month 1, every unit sees every cut | 50.9, 50.9, 50.9 | 66.7, 64.5, 67.0 | 1.30 |

## Where the hour goes: 180 components, 14 + 6 units, 60 tanks, month 1

Mean of the three runs. A cause is timed by doing its work once more, outside the hour.

| Cause | Before, µs | Share | After, µs | Share |
| --- | --- | --- | --- | --- |
| receipts into tanks | 728 | 19.0% | 568 | 20.6% |
| units DRUM | 663 | 17.3% | 572 | 20.7% |
| units SPLIT | 532 | 13.8% | 208 | 7.6% |
| receipts of the units' splits | 506 | 13.2% | 505 | 18.3% |
| digests of the units' streams | 347 | 9.0% | 235 | 8.5% |
| audits of the units | 201 | 5.2% | 124 | 4.5% |
| draws from tanks | 185 | 4.8% | 94 | 3.4% |
| units HCU | 173 | 4.5% | 75 | 2.7% |
| units CUT | 157 | 4.1% | 76 | 2.7% |
| balance of the whole site | 120 | 3.1% | 88 | 3.2% |
| records of the hour | 81 | 2.1% | 80 | 2.9% |
| heat of the charges | 18 | 0.5% | 8 | 0.3% |
| balance of the process | 14 | 0.4% | 12 | 0.4% |
| elements of the units' streams | 13 | 0.3% | 8 | 0.3% |
| units BUFFER | 1 | 0.0% | 1 | 0.0% |
| **named** | 3740 | **97.3%** | 2655 | **96.3%** |
| **the hour** | 3841 |  | 2758 |  |

## Where the hour goes: 180 components, 31 + 6 units, 60 tanks, month 1

Mean of the three runs. A cause is timed by doing its work once more, outside the hour.

| Cause | Before, µs | Share | After, µs | Share |
| --- | --- | --- | --- | --- |
| receipts into tanks | 1385 | 22.2% | 1080 | 24.6% |
| units SPLIT | 1365 | 21.9% | 540 | 12.3% |
| receipts of the units' splits | 900 | 14.5% | 900 | 20.5% |
| units DRUM | 662 | 10.6% | 570 | 13.0% |
| digests of the units' streams | 638 | 10.3% | 435 | 9.9% |
| audits of the units | 302 | 4.8% | 219 | 5.0% |
| draws from tanks | 184 | 3.0% | 95 | 2.2% |
| units HCU | 173 | 2.8% | 76 | 1.7% |
| units CUT | 157 | 2.5% | 76 | 1.7% |
| balance of the whole site | 121 | 1.9% | 87 | 2.0% |
| records of the hour | 89 | 1.4% | 88 | 2.0% |
| balance of the process | 23 | 0.4% | 18 | 0.4% |
| elements of the units' streams | 22 | 0.4% | 14 | 0.3% |
| heat of the charges | 18 | 0.3% | 8 | 0.2% |
| units BUFFER | 1 | 0.0% | 1 | 0.0% |
| **named** | 6037 | **97.0%** | 4209 | **95.8%** |
| **the hour** | 6224 |  | 4393 |  |
