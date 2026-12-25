# One settled hour of three fixed plants on x86-64, before and after RC-18

Before is `15c170b4`, the last commit without a step of RC-18. After is `a5f55c18`, a draft whose library and examples are those of the commit that landed.
Both ran in turn, three rounds, one process at a time, beside other people's builds (`loads.tsv`, of 128 threads). The month 12 starts with 365
releases on record.

| Plant | Month | Median hour before, µs | After, µs | Refinery-years per core-hour before | After | Factor of the medians |
| --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 834, 837, 866 | 319, 327, 326 | 493, 491, 475 | 1,289, 1,256, 1,259 | 2.6 |
| small | 12 | 1,679, 1,676, 1,674 | 317, 323, 329 | 245, 245, 245 | 1,298, 1,273, 1,248 | 5.2 |
| middle | 1 | 50,898, 50,389, 82,645 | 719, 719, 748 | 8, 8, 5 | 571, 572, 549 | 70.8 |
| middle | 12 | 50,798, 51,460, 55,004 | 742, 731, 750 | 8, 8, 7 | 554, 562, 548 | 69.3 |
| large | 1 | 59,769, 59,105, 61,136 | 2,056, 2,137, 2,106 | 7, 7, 7 | 200, 192, 195 | 28.4 |
| large | 12 | 59,819, 59,137, 61,518 | 2,058, 2,063, 2,124 | 7, 7, 7 | 200, 199, 193 | 29.0 |

Every round of one commit ended at the same state digest.
