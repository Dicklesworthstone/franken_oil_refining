#!/usr/bin/env python3
"""Write BD-035's catalogue fixtures: one directory per case, each holding a `sources.toml` (or none).

Every case starts from the first three rows of the live `registries/sources.toml` (with `meta.rows = 3`), so the
honest case is real catalogue text and each planted case differs from it by one defect:
- `honest/`: the three rows;
- `planted_unknown_field/`: row 2 gains `zz_unknown = 1` (902, an unknown field);
- `planted_bare_id/`: row 2's id is the bare R5 id `EIA-02` (902, a bad id);
- `planted_schema_v2/`: `meta.version = 2` (902, an unknown schema version);
- `planted_duplicate_row/`: row 3 repeats row 1's id (902, `sources/duplicate-row`);
- `missing/`: no `sources.toml` at all, only a README (506 at the loader).

`crates/forl-src/tests/bd_035_catalogue.rs` loads each directory through forl-store. The script writes only under its
own directory, never deletes anything, and rewrites the same bytes on a rerun; `--check` reports drift instead.
Usage: python3 -I tests/fixtures/bd_035/make_fixtures.py [--check]
"""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIVE = HERE.parents[2] / "registries" / "sources.toml"
SEP = "\n[[source]]\n"


def honest() -> str:
    text = LIVE.read_text(encoding="utf-8")
    head, *rows = text.split(SEP)
    assert len(rows) == 242 and "\nrows = 242\n" in head, "the live catalogue changed shape"
    head = head.replace("\nrows = 242\n", "\nrows = 3\n")
    head = head.replace("# registries/sources.toml: the source catalogue", "# BD-035 fixture: three rows of the catalogue")
    rows = [r.rstrip("\n") for r in rows[:3]]
    return head + SEP + SEP.join(rows) + "\n"


def replace_once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, old
    return text.replace(old, new)


def cases() -> dict[str, str | None]:
    base = honest()
    blocks = base.split(SEP)
    out: dict[str, str | None] = {"honest": base}
    b = list(blocks)
    b[2] = b[2] + "\nzz_unknown = 1" if not b[2].endswith("\n") else b[2] + "zz_unknown = 1\n"
    out["planted_unknown_field"] = SEP.join(b)
    b = list(blocks)
    b[2] = replace_once(b[2], 'id = "SRC:EIA-02"', 'id = "EIA-02"')
    out["planted_bare_id"] = SEP.join(b)
    out["planted_schema_v2"] = replace_once(base, "\nversion = 1\n", "\nversion = 2\n")
    b = list(blocks)
    b[3] = replace_once(b[3], 'id = "SRC:EIA-03"', 'id = "SRC:EIA-01"')
    out["planted_duplicate_row"] = SEP.join(b)
    out["missing"] = None
    return out


MISSING_README = (
    "BD-035 fixture: a registries directory with no sources.toml. Loading the catalogue from here is forl-store's 506\n"
    "`input_missing_or_unreadable`.\n"
)


def main() -> int:
    check = "--check" in sys.argv[1:]
    drift = []
    for name, text in cases().items():
        d = HERE / name
        files = {"README.md": MISSING_README} if text is None else {"sources.toml": text}
        for fname, content in files.items():
            p = d / fname
            if check:
                if not p.exists() or p.read_text(encoding="utf-8") != content:
                    drift.append(str(p.relative_to(HERE)))
            else:
                d.mkdir(exist_ok=True)
                p.write_text(content, encoding="utf-8")
    if check:
        if drift:
            print("make_fixtures: drift in " + ", ".join(drift), file=sys.stderr)
            return 1
        print("make_fixtures: fixtures match")
    else:
        print("make_fixtures: wrote " + ", ".join(cases()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
