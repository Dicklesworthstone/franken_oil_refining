#!/usr/bin/env python3
"""Write BD-035's fixtures: one registries directory per case.

Catalogue cases (`sources.toml`) start from the first three rows of the live `registries/sources.toml` (with
`meta.rows = 3`), so the honest case is real catalogue text and each planted case differs from it by one defect:
- `honest/`: the three rows;
- `planted_unknown_field/`: row 2 gains `zz_unknown = 1` (902, an unknown field);
- `planted_bare_id/`: row 2's id is the bare R5 id `EIA-02` (902, a bad id);
- `planted_schema_v2/`: `meta.version = 2` (902, an unknown schema version);
- `planted_duplicate_row/`: row 3 repeats row 1's id (902, `sources/duplicate-row`).

Archive cases (`archive_snapshots.toml`, BD-002's schema) are synthetic: two rows shaped like WK0-01 (two parts, R5 ids
written bare, one part Partial) and WK0-02 (an `SRC:` id and a quarantine-only `local:` sub-manifest, both Captured),
and a designation with two stores. The digests are placeholders (SHA-256 of a label), never checked against bytes:
re-hashing is BD-038's. Each planted case differs from `archive_honest/` by one defect:
- `archive_status_disagrees/`: WK0-01 says Captured while a part is Partial (902, `archive/status-disagrees`);
- `archive_duplicate_row/`: the second row is also WK0-01 (902, `archive/duplicate-row`);
- `archive_unknown_store/`: WK0-01 names store `S-Z`, which the designation lacks (forl-src's decode refuses);
- `archive_instant_out_of_range/`: WK0-02 was retrieved in 2300, past `i64` ns (forl-src's decode refuses);
- `archive_wk0_11/`: the second row is `WK0-11`, outside WK0-01..WK0-10 (forl-src's decode refuses);
- `archive_uncatalogued/`: WK0-02 names `SRC:EPA-99`, which has no catalogue row (it loads; the catalogue check is
  508 `UncataloguedSource`).

`missing/` holds no registry file at all, only a README: loading either registry from it is forl-store's 506.

`crates/forl-src/tests/bd_035_catalogue.rs` and `bd_035_archive.rs` load these directories through forl-store. The
script writes only under its own directory, never deletes anything, and rewrites the same bytes on a rerun; `--check`
reports drift instead.
Usage: python3 -I tests/fixtures/bd_035/make_fixtures.py [--check]
"""

import hashlib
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


def digest(label: str) -> str:
    return "blake3:" + hashlib.sha256(label.encode()).hexdigest()


def archive_honest() -> str:
    d = digest
    return f"""# BD-035 fixture: a synthetic WK0 archive register in BD-002's schema (made by make_fixtures.py)

[designation]
open_data_03 = {{status = "default", decide_by = "2026-12-15", adr = ""}}
intake = "file:///forl-archive/intake"
stores = [
  {{store_id = "S-A", locator = "file:///forl-archive/a", device_id = "dev-a", media = "nvme", offsite = false, owner_role = "archivist"}},
  {{store_id = "S-B", locator = "object://forl-archive-b", device_id = "dev-b", media = "object", offsite = true, owner_role = "archivist", sentinel_blake3 = "{d("sentinel-b")[7:]}"}},
]

[[snapshot]]
snapshot_id = "WK0-01"
source_ids = ["EPA-21", "EPA-22"]
url = "https://example.invalid/icr"
retrieved_utc = "2026-12-01T17:09:02Z"
status = "Partial"
missing = ["https://example.invalid/icr/c4.zip"]
index_snapshot = "{d("wk0-01-index")}"
index_count = 3
file_count = 2
byte_total = 300
manifest = "{d("wk0-01-manifest")}"
terms_url = "https://example.invalid/terms"
terms_snapshot = "{d("wk0-01-terms")}"
rights_link = "Appendix I SRC:EPA-21, SRC:EPA-22"
intake = "file:///forl-archive/intake"
stores = ["S-A", "S-B"]
budget = {{cores = 1, mem_gb = 8.0, wall_min = 60.0}}
tools = {{python = "3.15.0", tool = "scripts/archive/forl_archive.py"}}
index_kind = "explicit"
files = [
  {{path = "example.invalid/icr/c1.accdb", byte_len = 100, blake3 = "{d("c1")[7:]}", part = "EPA-21"}},
  {{path = "example.invalid/icr/c2.zip", byte_len = 200, blake3 = "{d("c2")[7:]}", part = "EPA-22"}},
]
parts = [
  {{part = "EPA-21", manifest = "{d("wk0-01-epa-21")}", terms_snapshot = "{d("wk0-01-terms")}", status = "Captured", missing = [], file_count = 1}},
  {{part = "EPA-22", manifest = "{d("wk0-01-epa-22")}", terms_snapshot = "{d("wk0-01-terms")}", status = "Partial", missing = ["https://example.invalid/icr/c4.zip"], file_count = 1}},
]

[[snapshot]]
snapshot_id = "WK0-02"
source_ids = ["SRC:EPA-11", "local:EIP-FOIA-RY2024"]
url = "https://example.invalid/ghgrp"
retrieved_utc = "2026-11-30T05:16:43Z"
status = "Captured"
missing = []
index_snapshot = "{d("wk0-02-index")}"
index_count = 2
file_count = 2
byte_total = 30
manifest = "{d("wk0-02-manifest")}"
terms_url = "https://example.invalid/terms"
terms_snapshot = "{d("wk0-02-terms")}"
rights_link = "Appendix I SRC:EPA-11"
intake = "file:///forl-archive/intake"
stores = ["S-A"]
budget = {{cores = 1, mem_gb = 4.0, wall_min = 30.0}}
tools = {{python = "3.15.0"}}
files = [
  {{path = "example.invalid/ghgrp/y.csv", byte_len = 10, blake3 = "{d("y")[7:]}", part = "EPA-11:Y:RY2010"}},
  {{path = "foia/eip.pdf", byte_len = 20, blake3 = "{d("eip")[7:]}", part = "local:EIP-FOIA-RY2024"}},
]
parts = [
  {{part = "EPA-11:Y:RY2010", manifest = "{d("wk0-02-y")}", terms_snapshot = "{d("wk0-02-terms")}", status = "Captured", missing = []}},
  {{part = "local:EIP-FOIA-RY2024", manifest = "{d("wk0-02-eip")}", terms_snapshot = "{d("wk0-02-eip-terms")}", status = "Captured", missing = []}},
]
"""


def second_row(text: str) -> int:
    return text.index('snapshot_id = "WK0-02"')


def in_second_row(text: str, old: str, new: str) -> str:
    at = second_row(text)
    return text[:at] + replace_once(text[at:], old, new)


def in_first_row(text: str, old: str, new: str) -> str:
    at = second_row(text)
    return replace_once(text[:at], old, new) + text[at:]


def cases() -> dict[str, dict[str, str]]:
    base = honest()
    blocks = base.split(SEP)
    out: dict[str, dict[str, str]] = {"honest": {"sources.toml": base}}
    b = list(blocks)
    b[2] = b[2] + "\nzz_unknown = 1" if not b[2].endswith("\n") else b[2] + "zz_unknown = 1\n"
    out["planted_unknown_field"] = {"sources.toml": SEP.join(b)}
    b = list(blocks)
    b[2] = replace_once(b[2], 'id = "SRC:EIA-02"', 'id = "EIA-02"')
    out["planted_bare_id"] = {"sources.toml": SEP.join(b)}
    out["planted_schema_v2"] = {"sources.toml": replace_once(base, "\nversion = 1\n", "\nversion = 2\n")}
    b = list(blocks)
    b[3] = replace_once(b[3], 'id = "SRC:EIA-03"', 'id = "SRC:EIA-01"')
    out["planted_duplicate_row"] = {"sources.toml": SEP.join(b)}
    out["missing"] = {"README.md": MISSING_README}

    a = archive_honest()
    archive = {
        "archive_honest": a,
        "archive_status_disagrees": in_first_row(a, 'status = "Partial"\nmissing', 'status = "Captured"\nmissing'),
        "archive_duplicate_row": in_second_row(a, 'snapshot_id = "WK0-02"', 'snapshot_id = "WK0-01"'),
        "archive_unknown_store": in_first_row(a, 'stores = ["S-A", "S-B"]', 'stores = ["S-A", "S-Z"]'),
        "archive_instant_out_of_range": in_second_row(
            a, 'retrieved_utc = "2026-11-30T05:16:43Z"', 'retrieved_utc = "2300-01-01T00:00:00Z"'
        ),
        "archive_wk0_11": in_second_row(a, 'snapshot_id = "WK0-02"', 'snapshot_id = "WK0-11"'),
        "archive_uncatalogued": in_second_row(a, '"SRC:EPA-11", "local:', '"SRC:EPA-99", "local:'),
    }
    for name, text in archive.items():
        out[name] = {"archive_snapshots.toml": text}
    return out


MISSING_README = (
    "BD-035 fixture: a registries directory with no registry file. Loading the source catalogue or the WK0 archive\n"
    "register from here is forl-store's 506 `input_missing_or_unreadable`.\n"
)


def main() -> int:
    check = "--check" in sys.argv[1:]
    drift = []
    for name, files in cases().items():
        d = HERE / name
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
