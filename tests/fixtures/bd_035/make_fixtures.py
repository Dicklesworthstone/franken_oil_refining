#!/usr/bin/env python3
"""Write BD-035's fixtures: one registries directory per case.

Catalogue cases (`sources.toml`) start from the first three rows of the live `registries/sources.toml` (with
`meta.rows = 3`), so the honest case is real catalogue text and each planted case differs from it by one defect:
- `honest/`: the three rows;
- `planted_unknown_field/`: row 2 gains `zz_unknown = 1` (902, an unknown field);
- `planted_bare_id/`: row 2's id is the bare R5 id `EIA-02` (902, a bad id);
- `planted_schema_v2/`: `meta.version = 2` (902, an unknown schema version);
- `planted_duplicate_row/`: row 3 repeats row 1's id (902, `sources/duplicate-row`).

Archive cases (`archive_snapshots.toml`, BD-002's schema) are synthetic. `archive_honest/` holds ten rows, WK0-01..WK0-10,
one each, and a designation with two stores. WK0-01 has two parts with R5 ids written bare, one part Partial; WK0-02
has an `SRC:` id and a quarantine-only `local:` sub-manifest, both Captured; WK0-05 has two parts, `GEO-02` (the HIFLD
DataLumos archive) and `EIA-25` (the Atlas mirrors), both Captured; WK0-09 has four parts, one Partial; WK0-10's one
part is SourceGone. The other rows' sources follow the live captures. The digests are placeholders (SHA-256 of a
label), never checked against bytes: re-hashing is BD-038's. `archive_wk0_05_partial/` is also honest: WK0-05 with
its `EIA-25` part Partial, so the row reads Partial. Each planted case differs from `archive_honest/` by one defect:
- `archive_status_disagrees/`: WK0-01 says Captured while a part is Partial (902, `archive/status-disagrees`);
- `archive_status_disagrees_sourcegone/`: WK0-05 says Captured while its `EIA-25` part is SourceGone (902,
  `archive/status-disagrees`);
- `archive_duplicate_row/`: the second row is also WK0-01 (902, `archive/duplicate-row`);
- `archive_duplicate_wk0_09/`: a second WK0-09 row ends the file (902, `archive/duplicate-row`);
- `archive_unlisted_part/`: a WK0-03 file names part `EPA-15:Facility`, which is not in its parts (902,
  `archive/part-unlisted`);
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


def lost(path: str) -> str:
    return "https://example.invalid/" + path


# WK0-03..WK0-10: (snapshot id, source ids, retrieved, stores, parts); a part is (name, status, missing, mirror).
GENERATED = [
    ("WK0-03", ["EPA-15"], "2026-11-30T06:51:57Z", ["S-A"],
     [("EPA-15:BasicData", "Captured", [], None), ("EPA-15:BasicPlus", "Captured", [], None)]),
    ("WK0-04", ["EPA-17"], "2026-11-30T08:45:45Z", ["S-A"], [("EPA-17", "Partial", [lost("nei/tsd.png")], None)]),
    ("WK0-05", ["GEO-02", "EIA-25"], "2026-12-01T09:00:00Z", ["S-A", "S-B"],
     [("GEO-02", "Captured", [], None), ("EIA-25", "Captured", [], None)]),
    ("WK0-06", ["FED-14"], "2026-11-30T03:45:06Z", ["S-B"], [("FED-14", "Captured", [], None)]),
    ("WK0-07", ["FED-31"], "2026-11-30T07:46:48Z", [], [("FED-31", "Captured", [], None)]),
    ("WK0-08", ["ST-01"], "2026-11-30T04:59:02Z", [], [("ST-01", "Captured", [], None)]),
    ("WK0-09", ["ASY-12", "CA-26", "ASY-15", "CA-03"], "2026-11-30T07:32:38Z", ["S-A"],
     [("ASY-12", "Captured", [], None), ("CA-26", "Captured", [], None), ("ASY-15", "Captured", [], None),
      ("CA-03", "Partial", [lost("crude/ca-03.csv")], None)]),
    ("WK0-10", ["FED-25"], "2026-11-30T03:13:35Z", ["S-B"],
     [("FED-25", "SourceGone", [lost("fed-25/")], "https://web.archive.org/web/2026/https://example.invalid/fed-25/")]),
]


def quoted(items: list[str]) -> str:
    return "[" + ", ".join(f'"{i}"' for i in items) + "]"


def generated_row(snapshot_id: str, sources: list[str], retrieved: str, stores: list[str], parts: list) -> str:
    """One row in BD-002's shape; its status follows its parts the way the registry derives it."""
    d = digest
    key = snapshot_id.lower()
    statuses = [p[1] for p in parts]
    if all(st == "Captured" for st in statuses):
        status = "Captured"
    elif len(parts) == 1:
        status = statuses[0]
    else:
        status = "Partial"
    missing = [m for _, _, ms, _ in parts for m in ms]
    lines = [
        "",
        "[[snapshot]]",
        f'snapshot_id = "{snapshot_id}"',
        f"source_ids = {quoted(sources)}",
        f'url = "https://example.invalid/{key}"',
        f'retrieved_utc = "{retrieved}"',
        f'status = "{status}"',
        f"missing = {quoted(missing)}",
    ]
    if status == "SourceGone":
        lines += ['last_seen = "2026-11-15"', f'mirror = "{parts[0][3]}"']
    lines += [
        f'index_snapshot = "{d(key + "-index")}"',
        f"index_count = {len(parts) + 1}",
        f"file_count = {len(parts)}",
        f"byte_total = {100 * len(parts)}",
        f'manifest = "{d(key + "-manifest")}"',
        'terms_url = "https://example.invalid/terms"',
        f'terms_snapshot = "{d(key + "-terms")}"',
        f'rights_link = "Appendix I {", ".join("SRC:" + s for s in sources)}"',
        'intake = "file:///forl-archive/intake"',
        f"stores = {quoted(stores)}",
        "budget = {cores = 1, mem_gb = 4.0, wall_min = 30.0}",
        'tools = {python = "3.15.0"}',
        "files = [",
    ]
    for i, (name, _, _, _) in enumerate(parts):
        lines.append(
            f'  {{path = "example.invalid/{key}/f{i}.bin", byte_len = 100, blake3 = "{d(key + "-f" + str(i))[7:]}", '
            f'part = "{name}"}},'
        )
    lines += ["]", "parts = ["]
    for name, st, ms, mirror in parts:
        tail = f', mirror = "{mirror}"' if mirror else ""
        lines.append(
            f'  {{part = "{name}", manifest = "{d(key + "-" + name)}", terms_snapshot = "{d(key + "-terms")}", '
            f'status = "{st}", missing = {quoted(ms)}{tail}}},'
        )
    lines.append("]")
    return "\n".join(lines) + "\n"


def with_part(rows: list, snapshot_id: str, part: str, status: str, missing: list[str], mirror=None) -> list:
    """`rows` with one part's status changed; the row's own status follows it."""
    out = []
    for sid, sources, retrieved, stores, parts in rows:
        if sid == snapshot_id:
            parts = [(n, status, missing, mirror) if n == part else (n, st, ms, mr) for n, st, ms, mr in parts]
        out.append((sid, sources, retrieved, stores, parts))
    return out


def row_span(text: str, snapshot_id: str) -> tuple[int, int]:
    start = text.index(f'[[snapshot]]\nsnapshot_id = "{snapshot_id}"')
    end = text.find("\n[[snapshot]]", start)
    return start, len(text) if end < 0 else end + 1


def archive_honest(rows: list | None = None) -> str:
    rows = GENERATED if rows is None else rows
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
""" + "".join(generated_row(*row) for row in rows)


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
        "archive_wk0_05_partial": archive_honest(
            with_part(GENERATED, "WK0-05", "EIA-25", "Partial", [lost("atlas/eia-25.zip")])
        ),
        "archive_status_disagrees": in_first_row(a, 'status = "Partial"\nmissing', 'status = "Captured"\nmissing'),
        "archive_status_disagrees_sourcegone": replace_once(
            archive_honest(with_part(GENERATED, "WK0-05", "EIA-25", "SourceGone", [lost("atlas/")], lost("mirror/"))),
            'snapshot_id = "WK0-05"\nsource_ids = ["GEO-02", "EIA-25"]\nurl = "https://example.invalid/wk0-05"\nretrieved_utc = "2026-12-01T09:00:00Z"\nstatus = "Partial"',
            'snapshot_id = "WK0-05"\nsource_ids = ["GEO-02", "EIA-25"]\nurl = "https://example.invalid/wk0-05"\nretrieved_utc = "2026-12-01T09:00:00Z"\nstatus = "Captured"',
        ),
        "archive_duplicate_row": in_second_row(a, 'snapshot_id = "WK0-02"', 'snapshot_id = "WK0-01"'),
        "archive_duplicate_wk0_09": a + "\n" + a[slice(*row_span(a, "WK0-09"))].rstrip("\n") + "\n",
        "archive_unlisted_part": replace_once(
            a,
            '{path = "example.invalid/wk0-03/f1.bin", byte_len = 100, blake3 = "' + digest("wk0-03-f1")[7:] + '", part = "EPA-15:BasicPlus"}',
            '{path = "example.invalid/wk0-03/f1.bin", byte_len = 100, blake3 = "' + digest("wk0-03-f1")[7:] + '", part = "EPA-15:Facility"}',
        ),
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
