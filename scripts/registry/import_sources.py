#!/usr/bin/env python3
"""Write registries/sources.toml, the source catalogue (BD-035; plan §49.1-§49.3, Appendix I).

The catalogue is a mechanical import (§49.2: "columns copied, never retyped"):
- every RR5 CSV column (planning/research/R5_public_data_catalog.csv, 242 rows) is copied verbatim, under its CSV
  name, with the bare R5 id written as `SRC:<id>`;
- the D10-v2 rights and consumer columns come from Appendix I's Rights and FORL cells, which the plan makes
  authoritative and the CSV does not carry.

Before writing, the import checks itself against the plan: Appendix I's copied columns (P, Ver, Status) must agree
with the CSV row for row, and the rows it writes must reproduce Appendix I's per-family count table exactly. Any
disagreement stops the import; nothing is repaired.

Derived fields, each a stated rule rather than a judgment:
- `family`: the id prefix (EIA, FED, EPA, ST, CA, ASY, INT, GEO) mapped to §49.2's `SourceFamily`;
- `health`: the first word of the status head (the text before the first `:`, `;`, `(`, `,` or ` - `, which is
  exactly Appendix I's Status cell, cut at a space or `/`), mapped
  to §49.2's `SourceHealth`, so "active but stale" is Active and "archived/active" is Archived;
- `obligations`: forl-src's obligation ids (`crates/forl-src/src/licence.rs`). A code that carries a payload names
  this source (`at:SRC:EIA-01` is EIA-01's attribution notice, `k:SRC:EIA-01` its key), except share-alike, whose
  payload is the licence when the CSV terms name it (`SA_LICENCE`, checked against the CSV text) and otherwise the
  source itself, which makes two share-alike sources conflict unless they are the same row (fail-closed).

Python 3.11+ and the standard library suffice. `--check` compares the committed file and exits 1 on drift.
"""
from __future__ import annotations

import argparse
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSV_PATH = "planning/research/R5_public_data_catalog.csv"
PLAN_PATH = "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"
OUT_PATH = "registries/sources.toml"
CLASSIFIER = "D10-v2"
CSV_COLUMNS = [
    "id", "jurisdiction", "publisher", "dataset_name", "form_or_series_id", "url", "api_or_download_route", "format",
    "granularity_entity", "granularity_geo", "frequency", "publication_lag", "history_start", "licence_terms",
    "status_2026", "key_fields", "what_it_answers", "what_it_cannot", "gym_use", "priority", "verified_on",
    "verification_method",
]
FAMILY = {
    "EIA": "Eia", "FED": "FedOther", "EPA": "Epa", "ST": "StateOrDistrict", "CA": "Canada", "ASY": "Assay",
    "INT": "Intl", "GEO": "Geo",
}
# Appendix I's count table names its families in this order.
COUNT_ROWS = [
    ("EIA", "EIA"), ("Other US federal", "FED"), ("EPA", "EPA"), ("US states and districts", "ST"),
    ("Canada", "CA"), ("Crude assays", "ASY"), ("Mexico and international", "INT"),
    ("Geospatial, satellite, grid", "GEO"),
]
HEALTH = {
    "active": "Active", "active-redefined": "ActiveRedefined", "delayed": "Delayed", "suspended": "Suspended",
    "discontinued": "Discontinued", "archived": "Archived", "unknown": "Unknown",
}
VER = {"API": "api-call", "PAGE": "fetched-page", "SNIP": "search-snippet", "MEM": "memory-unverified"}
TIERS = {"A", "B-at", "B-sa", "C", "REF"}
RIGHTS = {"RA", "FR", "SA", "IM", "RO"}
PAYLOAD = {"at", "k", "3p", "sl", "sa"}
BARE = {"nc", "cp", "tu", "nd"}
CONSUMERS = {"XW", "AC", "AS", "AS(A)", "AS(B)", "AS(ref)", "HC", "FL", "CVC", "GZ", "EM", "CT", "NB", "RL", "GS",
             "WF", "PP", "CX"}
# Share-alike licences, each with the phrase the CSV's licence_terms must contain for the mapping to apply.
SA_LICENCE = {
    "GEO-04": ("ODbL-1.0", "ODbL 1.0"),
    "INT-04": ("CC-BY-NC-SA-4.0-IGO", "CC BY-NC-SA 4.0 IGO"),
}
RIGHTS_CELL = re.compile(r"(?:(A|B-at|B-sa|C|REF)/(RA|FR|SA|IM|RO)|— \(no data\))(?: \{([a-z0-9,]+)\})?\Z")


class ImportError_(Exception):
    pass


def require(ok: bool, message: str) -> None:
    if not ok:
        raise ImportError_(message)


def read_csv(root: Path) -> list[dict[str, str]]:
    with open(root / CSV_PATH, newline="", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        require(reader.fieldnames == CSV_COLUMNS, f"CSV columns changed: {reader.fieldnames}")
        rows = list(reader)
    ids = [r["id"] for r in rows]
    require(len(ids) == len(set(ids)), "duplicate CSV id")
    for r in rows:
        for k, v in r.items():
            require(v == v.strip() and v, f"{r['id']}.{k}: empty or padded cell")
            require(not any(ord(c) < 32 or ord(c) == 127 for c in v), f"{r['id']}.{k}: control character")
    return rows


def appendix(root: Path) -> str:
    plan = (root / PLAN_PATH).read_text(encoding="utf-8")
    start = plan.index("## Appendix I · Public data source catalogue")
    end = plan.find("\n## ", start + 1)
    return plan[start:] if end < 0 else plan[start:end]


def appendix_rows(app: str) -> dict[str, list[str]]:
    rows: dict[str, list[str]] = {}
    for line in app.splitlines():
        if not line.startswith("| `SRC:"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
        require(len(cells) == 11, f"Appendix I row with {len(cells)} cells: {line[:80]}")
        sid = cells[0].strip("`")
        require(sid not in rows, f"Appendix I lists {sid} twice")
        rows[sid] = cells
    return rows


def count_table(app: str) -> dict[str, list[int]]:
    out: dict[str, list[int]] = {}
    names = {name for name, _ in COUNT_ROWS}
    for line in app.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
        if len(cells) == 10 and cells[0] in names:
            out[cells[0]] = [int(c) for c in cells[1:]]
    require(set(out) == names, f"Appendix I count table rows: {sorted(out)}")
    return out


def status_head(text: str) -> str:
    """The head Appendix I's Status column copies: the text before the first `:`, `;`, `(`, `,` or ` - `."""
    return re.split(r"\s*(?:[:;(,]|\s-\s)", text, maxsplit=1)[0].strip()


def health(text: str) -> str:
    word = re.split(r"[ /]", status_head(text), maxsplit=1)[0]
    require(word in HEALTH, f"status head {status_head(text)!r} has no SourceHealth")
    return HEALTH[word]


def obligation_ids(sid: str, row: dict[str, str], codes: list[str]) -> list[str]:
    out = []
    for code in codes:
        if code in BARE:
            out.append(code)
        elif code == "sa" and row["id"] in SA_LICENCE:
            licence, phrase = SA_LICENCE[row["id"]]
            require(phrase in row["licence_terms"], f"{sid}: CSV terms do not name {phrase!r}")
            out.append(f"sa:{licence}")
        elif code in PAYLOAD:
            out.append(f"{code}:{sid}")
        else:
            raise ImportError_(f"{sid}: unknown obligation code {code!r}")
    require(len(out) == len(set(out)), f"{sid}: an obligation repeats")
    return out


def build(root: Path) -> tuple[list[dict], dict[str, list[int]]]:
    csv_rows = read_csv(root)
    app = appendix(root)
    arows = appendix_rows(app)
    require(set(arows) == {f"SRC:{r['id']}" for r in csv_rows}, "Appendix I and the CSV list different ids")
    for sid in SA_LICENCE:
        require(f"SRC:{sid}" in arows, f"SA_LICENCE names {sid}, which is not a row")
    out = []
    for r in csv_rows:
        sid = f"SRC:{r['id']}"
        cells = arows[sid]
        # The columns Appendix I copies from the CSV must agree with it.
        require(cells[7] == r["priority"], f"{sid}: Appendix I P {cells[7]} vs CSV {r['priority']}")
        require(cells[6] == status_head(r["status_2026"]), f"{sid}: Appendix I status {cells[6]!r} vs CSV head")
        ver = cells[8]
        unverified = ver.endswith("·U")
        require(VER.get(ver.removesuffix("·U")) == r["verification_method"], f"{sid}: Ver {ver} vs CSV method")
        require(unverified == (r["verified_on"] == "unverified"), f"{sid}: Ver {ver} vs CSV verified_on")
        m = RIGHTS_CELL.match(cells[9])
        require(m is not None, f"{sid}: Rights cell {cells[9]!r}")
        tier, right, codes = m.group(1), m.group(2), (m.group(3) or "")
        consumers = [] if cells[10] == "—" else cells[10].split()
        require(all(c in CONSUMERS for c in consumers), f"{sid}: FORL cell {cells[10]!r}")
        require(len(consumers) == len(set(consumers)), f"{sid}: a consumer repeats")
        prefix = r["id"].split("-", 1)[0]
        require(prefix in FAMILY, f"{sid}: no family for prefix {prefix}")
        row = {"id": sid, "family": FAMILY[prefix]}
        for k in CSV_COLUMNS[1:]:
            row[k] = r[k]
        row["health"] = health(r["status_2026"])
        row["tier"] = tier or "none"
        if right:
            row["redistribution"] = right
        row["obligations"] = obligation_ids(sid, r, codes.split(",") if codes else [])
        row["consumers"] = consumers
        out.append(row)
    return out, count_table(app)


def check_counts(rows: list[dict], table: dict[str, list[int]]) -> None:
    for name, prefix in COUNT_ROWS:
        fam = [r for r in rows if r["id"].split(":")[1].split("-")[0] == prefix]
        got = [
            len(fam),
            sum(r["priority"] == "P0" for r in fam),
            sum(r["verified_on"] != "unverified" for r in fam),
            *(sum(r["tier"] == t for r in fam) for t in ("A", "B-at", "B-sa", "C", "REF", "none")),
        ]
        require(got == table[name], f"Appendix I counts for {name}: table {table[name]}, rows {got}")


def q(s: str) -> str:
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ord(ch) < 32 or ord(ch) == 127:
            out.append(f"\\u{ord(ch):04X}")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def render(rows: list[dict]) -> str:
    lines = [
        "# registries/sources.toml: the source catalogue, one row per SRC:<id> (plan §49.2; BD-035).",
        "# Generated by scripts/registry/import_sources.py from the RR5 CSV (every column, verbatim) and",
        "# Appendix I's D10-v2 Rights and FORL cells. Do not edit by hand: change the CSV or the plan and",
        "# re-run the import; `--check` reports drift.",
        "",
        "[meta]",
        "version = 1",
        'bead = "BD-035"',
        f"classifier = {q(CLASSIFIER)}",
        f"csv = {q(CSV_PATH)}",
        f"rights = {q(PLAN_PATH + ', Appendix I')}",
        f"rows = {len(rows)}",
    ]
    for r in rows:
        lines += ["", "[[source]]"]
        for k, v in r.items():
            if isinstance(v, list):
                lines.append(f"{k} = [" + ", ".join(q(x) for x in v) + "]")
            else:
                lines.append(f"{k} = {q(v)}")
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="compare the committed file; exit 1 on drift")
    parser.add_argument("--root", type=Path, default=ROOT, help="the repository root")
    args = parser.parse_args(argv)
    try:
        rows, table = build(args.root)
        check_counts(rows, table)
    except ImportError_ as e:
        print(f"import_sources: {e}", file=sys.stderr)
        return 2
    text = render(rows)
    out = args.root / OUT_PATH
    if args.check:
        current = out.read_text(encoding="utf-8") if out.exists() else ""
        if current != text:
            print(f"import_sources: {OUT_PATH} drifts from the CSV and Appendix I; re-run the import", file=sys.stderr)
            return 1
        print(f"import_sources: {OUT_PATH} matches ({len(rows)} rows)")
        return 0
    out.write_text(text, encoding="utf-8")
    tu = sum("tu" in r["obligations"] for r in rows)
    print(f"import_sources: wrote {OUT_PATH} ({len(rows)} rows, {tu} with tu)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
