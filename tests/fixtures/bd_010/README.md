# BD-010 fixtures

These are one-page SitRep PDFs written by `make_fixtures.py`. Their first lines copy the issue-stamp layouts the real
reports print:

| Layout | Example | Fixtures |
|---|---|---|
| 2020–2024 | `Situation Report #1 \| Tuesday, July 9, 2024 \| 11:00 AM CDT` | `alpha_1.pdf`, `beta_1.pdf`, `old_1.pdf` |
| 2017 | `REPORT TIME & DATE: 10:00 AM EDT \| Friday, September 1, 2017` | `harvey_13.pdf`, `harvey_2.pdf` |
| 2005 (OE) | `September 22, 2005 (3:00 PM EDT)` | `katrina_092205_1500.pdf`, `rita_092605_1100.pdf` |
| date only | `Wednesday, July 10, 2024` | `alpha_2.pdf`: `published` must be the date interval `2024-07-10/2024-07-11` |

`scripts/archive/test_bd_010.py` serves them from a fixture site:
- an index whose event pages include a 301-then-302 chain and a PDF behind a 301;
- the archived Harvey route (a 301 to an article page that links an archived page);
- gone 2005 OE pages, whose mirror copies come from a fixture Wayback API.

The planted cases are made in the test:
- a `published` copied from the retrieval UTC;
- a date-only stamp given a fabricated clock time;
- a dead PDF link;
- a 2005 range with no mirror copy;
- a `Captured` label on a row with a gap;
- missing terms or rights.
