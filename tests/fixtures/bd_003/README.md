# BD-003 fixtures

`scripts/archive/test_bd_003.py` serves `site/` over real HTTP and runs `forl_archive.py` against it. The suite also
checks the committed fixture sets below without any network.

| Path | What it is |
|---|---|
| `site/` | The fixture site: an index page, a terms page, `a.xlsx`, `b.pdf` and `c.csv`. `a.xlsx` is placeholder text with no zip signature. The test serves it inside a real zip container (one member, fixed timestamp) when it copies the site, so the served bytes are what the name says. The committed file is never rewritten. |
| `honest_typed/` | The honest set, written 2026-11-30 by `python3 scripts/archive/test_bd_003.py --write-fixtures` from the copied site: a row, an intake and its evidence. It passes the base check, including the signature test. |
| `honest/` | The set written 2026-11-29, before the base check verified signatures. It archived the `a.xlsx` placeholder as served, so it now fails on exactly that file: `served_type_mismatch … a.xlsx: not a xlsx`, exit 5. It is kept as the evidence of what the signature test catches. |
| `planted_*.toml` | Planted rows over `honest/intake`: a flipped BLAKE3 (exit 8), a `Captured` row with a short count (exit 5) and a missing terms snapshot (exit 5). |

`--write-fixtures` writes only `honest_typed/`, and refuses if that directory exists. To regenerate it, move it aside
first; nothing is ever overwritten or deleted.
