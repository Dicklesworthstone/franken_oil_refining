# Forecast for the fuel of five units beside the design house's numbers (RC-33.71)

Written after the rule was stamped (09:46:20 UTC on 25 December 2026, sha256 af838e1fd87c64c4be21585c1dd73eda62e956fe7be5ba995f8da98e8c458551) and before any digit of the report was uncovered. From the test `heaters_design_house` on commit 3b5fa45fedf703feeac877105b565d41282144ed of my trial line, usual hour.

Net heat of the fuel for a tonne of feed, Gcal:

| Unit | Feed, t/h | FORL | Copy of Detroit | Copy of Taranto |
| --- | ---: | ---: | ---: | ---: |
| Crude unit | 637.5 | 0.1043 | 0.0557 | 0.0831 |
| Vacuum unit | 416.1 | 0.0421 | 0.0225 | 0.0335 |
| Reformer | 54.0 | 0.3501 | 0.4989 | 0.6861 |
| Gas oil hydrotreater | 110.1 | 0.0614 | 0.0478 | 0.0762 |
| Coker | 195.4 | 0.1554 | 0.1801 | has none |
| Crude and vacuum units for a tonne of crude | | 0.1318 | 0.0703 | 0.1050 |

FORL's share of residue: 0.6528 t for a tonne of crude.

## A slip in the rule

The rule expects judgment 1 to fail "because the reformer burns far too little: Taranto's took three times as much fuel for a tonne of feed". That number came from a comparison that divided FORL's fuel by the naphtha and the gas that comes back to the reformer together. By the naphtha alone Taranto's took about twice as much. The rule stays as it was stamped. I still expect judgment 1 to fail, for the reformer.

## Told

- Gross heat instead of net: 0.1146, 0.0463, 0.3849, 0.0675, 0.1709.
- The hydrotreater behind an exchanger that comes within 48 K: 0.0345. The coker without recycle: 0.1162.
- Second calculation, first hour of the day file: 0.10427, 0.04209, 0.35013, 0.06142, 0.15543.
