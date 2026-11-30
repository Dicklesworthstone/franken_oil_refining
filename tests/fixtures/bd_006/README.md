# BD-006 fixtures

These are TRI Basic Data Files (`basic_<year>_US.csv`) and Basic Plus member files (`US_1a_<year>.txt`,
`US_2a_<year>.txt`), shaped like the national downloads. `scripts/archive/test_bd_006.py` zips the Basic Plus members
deterministically and serves everything over HTTP on 127.0.0.1.

| Set | Files | Expected |
|---|---|---|
| honest | RY2023 and RY2024 Basic Data Files, unfiltered (refinery NAICS 324110 rows and other sectors); their Basic Plus members; `naics_query.json`, the query object's fixed fields | the WK0-03 check passes |
| planted | `basic_2024_US_prefiltered.csv` keeps only NAICS 324110 rows | the check fails: archived rows != served rows, and the file is not the served bytes |
| planted | `basic_2024_US_coerced_trifd.csv` drops the leading zero of `07036BYWYRFOOTO` and turns `62084SHLLLRTE11` into exponent form | the check fails: non-15-character TRIFDs, and the file is not the served bytes |

The other planted cases (a short year list, a missing Basic Plus file, a Basic Plus file filed under the Basic Data
part) are made in the test by changing what the fixture site serves or what a copy of the registry says.
