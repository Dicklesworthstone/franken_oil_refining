# BD-004 fixtures

Canonical CSV pairs for the "archive manifest and extraction evidence check" (WK0-01). The rows come from the
`process_units` table that `scripts/archive/jackcess_extract/MakeFixture.java` writes. That generator is shaped like
2011 Refinery ICR Component 1.

| Pair | A | B | Expected |
|---|---|---|---|
| honest | `honest_A.csv` | `honest_B.csv` | agree cell for cell: exit 0, available to the parser |
| planted | `planted_A.csv` | `planted_B.csv` | exit 5, unavailable to the parser, two cells listed: `facility_id` `01234` vs `1234.0` (class `float_coerced_id`) and `throughput_capacity` `-98` vs `-97` (class `value`) |

Run: `python3 scripts/archive/icr_capture.py compare --a tests/fixtures/bd_004/planted_A.csv --b tests/fixtures/bd_004/planted_B.csv`

The canonical form keeps NULL (an empty unquoted field, such as the last cell of `AR3D0110`) apart from a zero-length
string (`""`). Access stores the two differently.
