#!/usr/bin/env python3
"""Read a monthly EIA-814 Company Level Imports XLSX and sum reported customs receipts.

  python scripts/forecast/eia_company_imports.py summarize --period 2026-09 \
    --workbook import.xlsx --cores 1 --mem-gb 1 --wall-min 1

fetch --period YYYY-MM --ledger LEDGER --store STORE captures the dated EIA
monthly workbook. as-of with the same arguments and --as-of UTC verifies the
last complete capture by that instant. Both commands take the same budget
flags as summarize. A later download cannot establish earlier availability.

quality adds --region 'PADD 3' --basis processing --heavy-below-api 22
--sour-above-pct 1 to the as-of arguments. Each threshold is explicit. Shares
use crude receipt volumes and bound the contribution of unclassified lines.

Volumes are thousand barrels in the report month. Entry and processing districts
are two separate geographies. A company-file sum includes reported lines only.
"""

import argparse
from collections import Counter
import datetime as dt
from decimal import Decimal, InvalidOperation
from fractions import Fraction
import io
import json
import math
import posixpath
import re
import sys
import zipfile
import zlib
from xml.etree import ElementTree as ET

from openpyxl import load_workbook
from openpyxl.utils.exceptions import InvalidFileException

import eia_workbook_archive as workbooks
import eia_vintages as archive
import forl_forecast as ff


SOURCE = "SRC:EIA-08"
PARSER = "forl.eia-company-imports@1"
LANDING = "https://www.eia.gov/petroleum/imports/companylevel/"
NOTES = LANDING + "cli_note.php"
UNIT = "thousand barrels"
COLUMNS = ("RPT_PERIOD", "R_S_NAME", "LINE_NUM", "PROD_CODE", "PROD_NAME", "PORT_CODE",
           "PORT_CITY", "PORT_STATE", "PORT_PADD", "GCTRY_CODE", "CNTRY_NAME", "QUANTITY",
           "SULFUR", "APIGRAVITY", "PCOMP_RNAM", "PCOMP_SITEID", "PCOMP_SNAM", "PCOMP_STAT",
           "STATE_NAME", "PCOMP_PADD")
CRUDE = "025"
INTERMEDIATES = {"820", "830", "840", "850", "508", "509", "510"}
PADD = tuple(f"PADD {i}" for i in range(1, 6))


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def source_url(period):
    day = archive.period_date(period, "monthly")
    return f"{LANDING}archive/{day.year:04}/{day.year:04}_{day.month:02}/data/import.xlsx"


def identifier(value, field, *, width=None, integer_allowed=False, optional=False):
    if optional and value in (None, ""):
        return None
    if integer_allowed and type(value) is int and value >= 0:
        value = str(value)
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]+", value) or (width and len(value) != width):
        raise ff.Refused(511, "identifier_not_strict_string", 5, field=field,
                         detail="expected an intact digit identifier with its published precision")
    return value


def text_cell(value, field):
    if not isinstance(value, str) or not value.strip():
        unsupported(f"missing or invalid {field}")
    return value.strip()


def report_month(value, period):
    if isinstance(value, (dt.date, dt.datetime)):
        observed = value.strftime("%Y-%m")
    elif isinstance(value, (int, str)) and str(value) in {period.replace("-", ""), period[2:].replace("-", "")}:
        # The dictionary describes YYMM. The explicit requested year disambiguates its century.
        observed = period
    else:
        unsupported("expected the EIA reporting month as an Excel date, YYYYMM or YYMM")
    if observed != period:
        unsupported("workbook contains a report period outside the requested month")


def district(value, field):
    if value in ("", None):
        return "Unassigned"
    if type(value) not in (int, str) or str(value) not in {"1", "2", "3", "4", "5", "6", "7"}:
        unsupported(f"unknown district in {field}")
    return "PADD " + str(value)


def quantity(value):
    if type(value) is int and value >= 0:
        return value
    if isinstance(value, str) and re.fullmatch(r"[0-9]+", value):
        return int(value)
    if value is None or value in ("", "W", "NA", "--"):
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="company line has no reported import quantity")
    unsupported("expected a nonnegative whole thousand-barrel import quantity")


def quality(value, field):
    if value in (None, ""):
        return None
    lexical = str(value)
    if (type(value) not in (str, int, float) or len(lexical) > 128
            or not re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?", lexical)):
        unsupported(f"invalid {field} measurement")
    try:
        number = Decimal(lexical)
        if not number.is_finite() or abs(number.as_tuple().exponent) > 1000:
            raise InvalidOperation
    except InvalidOperation:
        unsupported(f"invalid {field} measurement")
    if field == "SULFUR" and not 0 <= number <= 100:
        unsupported("sulfur is a weight percent")
    return lexical


def observation(cells, period):
    report_month(cells["RPT_PERIOD"], period)
    if "SURVEY_ID" in cells and str(cells["SURVEY_ID"]) != "814":
        unsupported("workbook contains a non-EIA-814 survey row")
    code = identifier(cells["PROD_CODE"], "PROD_CODE", width=3)
    product = text_cell(cells["PROD_NAME"], "PROD_NAME")
    if (code == CRUDE) != (product.casefold() == "crude oil"):
        unsupported("EIA crude product code and name disagree")
    state = cells["PCOMP_STAT"]
    if state not in (None, "") and (not isinstance(state, str) or not re.fullmatch(r"[A-Z]{2}", state)):
        unsupported("invalid processing state abbreviation")
    site = identifier(cells["PCOMP_SITEID"], "PCOMP_SITEID", integer_allowed=True, optional=True)
    placeholder = any(str(cells[k] or "").strip().upper().startswith("UNKNOWN PROCESSOR")
                      for k in ("PCOMP_RNAM", "PCOMP_SNAM"))
    return {"importer": text_cell(cells["R_S_NAME"], "R_S_NAME"),
            "line": identifier(cells["LINE_NUM"], "LINE_NUM", integer_allowed=True),
            "product_code": code, "product_label": product,
            "port": identifier(cells["PORT_CODE"], "PORT_CODE", width=4),
            "entry_padd": district(cells["PORT_PADD"], "PORT_PADD"),
            "country": identifier(cells["GCTRY_CODE"], "GCTRY_CODE", width=3, integer_allowed=True),
            "country_label": text_cell(cells["CNTRY_NAME"], "CNTRY_NAME"),
            "quantity": quantity(cells["QUANTITY"]), "placeholder": placeholder,
            "site": None if placeholder else site, "processing_state": state or None,
            "processing_padd": district(cells["PCOMP_PADD"], "PCOMP_PADD"),
            "api_gravity": quality(cells["APIGRAVITY"], "APIGRAVITY") if code == CRUDE else None,
            "sulfur_weight_pct": quality(cells["SULFUR"], "SULFUR") if code == CRUDE else None}


XML = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
REL = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
PACKAGE_REL = "{http://schemas.openxmlformats.org/package/2006/relationships}"
EXACT_NUMERIC = {"QUANTITY", "APIGRAVITY", "SULFUR", "LINE_NUM", "GCTRY_CODE", "PCOMP_SITEID"}


def raw_numeric_cells(data):
    """Bind numeric source lexemes to the same IMPORTS sheet openpyxl reads.

    Existing date and string decoding stays with openpyxl. Quality measurements
    and integer identifiers bypass its conversion through Python float. Formula
    results and ambiguous cell types cannot become observed measurements.
    """
    def xml(part):
        declarations = part.replace(b"\x00", b"").upper()
        if b"<!DOCTYPE" in declarations or b"<!ENTITY" in declarations:
            unsupported("workbook XML entities are unsupported")
        try:
            return ET.fromstring(part)
        except ET.ParseError:
            unsupported("malformed monthly workbook XML")

    with zipfile.ZipFile(io.BytesIO(data)) as package:
        entries = package.infolist()
        names = [entry.filename for entry in entries]
        if (len(names) != len(set(names)) or any(entry.flag_bits & 1 for entry in entries)
                or sum(entry.file_size for entry in entries) > 128 * 1024 * 1024):
            unsupported("ambiguous, encrypted or oversized monthly workbook")
        workbook = xml(package.read("xl/workbook.xml"))
        if workbook.tag != XML + "workbook":
            unsupported("unsupported workbook namespace")
        sheets = workbook.findall(XML + "sheets/" + XML + "sheet")
        if len(sheets) != 1 or sheets[0].get("name") != "IMPORTS":
            unsupported("expected one IMPORTS worksheet in the monthly workbook")
        relationships = xml(package.read("xl/_rels/workbook.xml.rels"))
        if relationships.tag != PACKAGE_REL + "Relationships":
            unsupported("unsupported workbook relationship namespace")
        links = {}
        for relationship in relationships:
            identifier = relationship.get("Id")
            if (not identifier or identifier in links or relationship.tag != PACKAGE_REL + "Relationship"
                    or relationship.get("TargetMode", "Internal") != "Internal"):
                unsupported("ambiguous or external workbook relationship")
            links[identifier] = relationship
        link = links.get(sheets[0].get(REL + "id"))
        if link is None or link.get("Type") != REL[1:-1] + "/worksheet":
            unsupported("IMPORTS worksheet relationship is missing or has the wrong type")
        target = link.get("Target", "")
        if (not target or target.startswith("//") or any(mark in target for mark in ("\\", ":", "?", "#", "%"))
                or any(part in (".", "..") for part in target.split("/"))):
            unsupported("unsupported IMPORTS worksheet relationship target")
        path = target[1:] if target.startswith("/") else posixpath.join("xl", target)
        if path != posixpath.normpath(path) or not path.startswith("xl/") or path not in names:
            unsupported("IMPORTS worksheet relationship must resolve to one canonical workbook member")
        sheet = xml(package.read(path))
    if sheet.tag != XML + "worksheet":
        unsupported("unsupported IMPORTS worksheet namespace")
    numeric, seen, row_numbers = {}, set(), set()
    for row in sheet.findall(XML + "sheetData/" + XML + "row"):
        number = row.get("r", "")
        if not re.fullmatch(r"[1-9][0-9]{0,6}", number) or int(number) > 1048576 or number in row_numbers:
            unsupported("invalid or duplicate IMPORTS worksheet row")
        row_numbers.add(number)
        for cell in row.findall(XML + "c"):
            address = cell.get("r", "")
            coordinate = re.fullmatch(r"([A-U])([1-9][0-9]{0,6})", address)
            if coordinate is None or coordinate[2] != number or address in seen:
                unsupported("invalid, duplicate or out-of-schema IMPORTS cell address")
            seen.add(address)
            if cell.find(XML + "f") is not None:
                unsupported("formula cells cannot be observed EIA-814 inputs")
            kind = cell.get("t", "n")
            values = cell.findall(XML + "v")
            if (kind not in ("n", "s", "inlineStr", "d") or len(values) > 1
                    or kind != "inlineStr" and cell.find(XML + "is") is not None
                    or kind == "inlineStr" and values):
                unsupported("unsupported or ambiguous IMPORTS cell type")
            if kind == "n":
                numeric[address] = values[0].text if values else None
    return numeric


def lines(data, period):
    source_url(period)
    try:
        numeric = raw_numeric_cells(data)
        book = load_workbook(io.BytesIO(data), read_only=True, data_only=False, keep_links=False)
        try:
            if book.sheetnames != ["IMPORTS"]:
                unsupported("expected one IMPORTS worksheet in the monthly workbook")
            sheet = book["IMPORTS"]
            sheet.reset_dimensions()  # Re-read physical rows even when the dimension metadata is stale.
            records = sheet.iter_rows()
            names = tuple(cell.value for cell in next(records, ()))
            if set(names) not in (set(COLUMNS), set(COLUMNS) | {"SURVEY_ID"}) or len(set(names)) != len(names):
                unsupported("monthly EIA-814 columns are missing, duplicated or unrecognized")
            seen = set()
            for record in records:
                if all(cell.value is None for cell in record):
                    continue
                if len(record) > len(names):
                    unsupported("unexpected cells beyond the EIA-814 header")
                cells = dict.fromkeys(names)
                for name, cell in zip(names, record):
                    value = cell.value
                    address = getattr(cell, "coordinate", None)
                    if name in EXACT_NUMERIC and cell.data_type not in ("n", "s", "inlineStr"):
                        unsupported(f"unsupported numeric source type in {name}")
                    if name in EXACT_NUMERIC and address in numeric:
                        if cell.data_type != "n":
                            unsupported(f"date-styled or otherwise nonnumeric {name} cell")
                        value = numeric[address]
                    cells[name] = value
                row = observation(cells, period)
                key = row["importer"], row["line"]
                if key in seen:
                    unsupported("duplicate importer/line within the monthly workbook")
                seen.add(key)
                yield row
            if not seen:
                raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no reported EIA-814 lines")
        finally:
            book.close()
    except (zipfile.BadZipFile, InvalidFileException, KeyError, ValueError, OSError, EOFError, IndexError, TypeError,
            SyntaxError, RuntimeError, NotImplementedError, zlib.error) as exc:
        unsupported(f"unreadable monthly EIA-814 workbook ({type(exc).__name__})")


def summarize(data, period):
    products, counts, labels = Counter(), Counter(), {}
    by_entry, by_processing, unknown_state = Counter(), Counter(), Counter()
    for row in lines(data, period):
        amount, code = row["quantity"], row["product_code"]
        if code in labels and labels[code] != row["product_label"]:
            unsupported("one product code has conflicting labels")
        labels[code] = row["product_label"]
        counts[code] += 1
        products[code] += amount
        if code == CRUDE:
            by_entry[row["entry_padd"]] += amount
            by_processing[row["processing_padd"]] += amount
            if row["placeholder"]:
                unknown_state[row["processing_state"] or "Unassigned"] += amount
    result = {"schema": "forl.eia.company-imports.v1", "parser": PARSER, "source_id": SOURCE,
              "publisher": "U.S. Energy Information Administration, Form EIA-814",
              "url": source_url(period), "definitions_url": NOTES, "period": period, "unit": UNIT,
              "observation_kind": "ImportedReceiptsByCustomsMonth", "qualification_asserted": False,
              "row_count": sum(counts.values()), "crude_row_count": counts[CRUDE],
              "all_products_total": str(sum(products.values())), "crude_total": str(products[CRUDE]),
              "products": [{"code": code, "label": labels[code], "quantity": str(products[code]),
                            "rows": counts[code], "category": "Crude" if code == CRUDE else
                            "Intermediate" if code in INTERMEDIATES else "OtherProduct"} for code in sorted(labels)],
              "placeholder_crude_total": str(sum(unknown_state.values())),
              "placeholder_crude_by_processing_state": {k: str(v) for k, v in sorted(unknown_state.items())}}
    for key, values in (("entry", by_entry), ("processing", by_processing)):
        result[f"crude_by_{key}_padd"] = {p: str(values[p]) for p in PADD}
        result[f"unassigned_{key}_padd"] = str(values["Unassigned"])
        result[f"outside_five_{key}_padd"] = str(values["PADD 6"] + values["PADD 7"])
    return result


def completed_month(period, stamp):
    if period >= stamp[:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=period,
                         detail="monthly company file cannot be observed before report month-end")


def fetch_input(ledger, store, period):
    url = source_url(period)
    completed_month(period, ff.iso(ff.now()))
    return workbooks.capture(ledger, store, url=url, source_id=SOURCE, parser=PARSER,
                             validate=lambda data: summarize(data, period))


def verified_month(ledger, store, cutoff, period):
    data, receipt = workbooks.select(ledger, store, cutoff, url=source_url(period), source_id=SOURCE, parser=PARSER)
    completed_month(period, receipt["utc"])
    return data, receipt


def as_of(ledger, store, cutoff, period):
    data, receipt = verified_month(ledger, store, cutoff, period)
    return dict(summarize(data, period), as_of=cutoff, archive=receipt, availability_basis="FirstFetch")


def declared_cut(value, field):
    if not isinstance(value, str) or not re.fullmatch(r"-?[0-9]+(?:\.[0-9]+)?", value):
        unsupported("quality thresholds must be explicit decimal strings")
    cut = Decimal(value)
    if field == "sulfur" and not 0 <= cut <= 100:
        unsupported("sour sulfur threshold must be between 0 and 100 weight percent")
    return cut


def share_result(classified, total):
    confirmed, excluded = classified[True], classified[False]
    unknown = total - confirmed - excluded
    classified_volume = confirmed + excluded
    low = str(Fraction(confirmed, total)) if total else None
    high = str(Fraction(confirmed + unknown, total)) if total else None
    return {"qualifying_volume": str(confirmed), "nonqualifying_volume": str(excluded),
            "unclassified_volume": str(unknown), "share_of_classifiable_volume":
                str(Fraction(confirmed, classified_volume)) if classified_volume else None,
            "share_of_all_receipts": low if unknown == 0 else None,
            "share_bounds_all_receipts": {"min": low, "max": high}}


def quality_shares(data, period, region, basis, heavy_below_api, sour_above_pct):
    """Volume-weighted heavy, sour and joint shares, with exact missing-measurement bounds."""
    if region not in (*PADD, "US") or basis not in ("processing", "entry"):
        unsupported("select US or a single PADD and specify processing or entry geography")
    api_cut = declared_cut(heavy_below_api, "API")
    sulfur_cut = declared_cut(sour_above_pct, "sulfur")
    classes = {metric: Counter() for metric in ("heavy", "sour", "heavy_and_sour")}
    total, count, placeholder, unassigned, outside = 0, 0, 0, 0, 0
    for row in lines(data, period):
        if row["product_code"] != CRUDE:
            continue
        amount, district_id = row["quantity"], row[basis + "_padd"]
        if district_id == "Unassigned":
            unassigned += amount
            continue
        if district_id not in PADD:
            outside += amount
            continue
        if region != "US" and district_id != region:
            continue
        count += 1
        total += amount
        if row["placeholder"]:
            placeholder += amount
        api, sulfur = row["api_gravity"], row["sulfur_weight_pct"]
        heavy = None if api is None else Decimal(api) < api_cut
        sour = None if sulfur is None else Decimal(sulfur) > sulfur_cut
        # A known failing measurement excludes a row from the joint event even when its other assay is missing.
        joint = False if False in (heavy, sour) else None if None in (heavy, sour) else True
        for metric, outcome in (("heavy", heavy), ("sour", sour), ("heavy_and_sour", joint)):
            classes[metric][outcome] += amount
    return {"schema": "forl.eia.company-import-quality.v1", "source_id": SOURCE, "parser": PARSER,
            "publisher": "U.S. Energy Information Administration, Form EIA-814", "url": source_url(period),
            "period": period, "region": region, "geography": basis, "national_scope": "PADD 1 through PADD 5",
            "unit": UNIT, "share_unit": "fraction", "observation_kind": "ImportedReceiptsByCustomsMonth",
            "heavy_api_gravity_below": str(api_cut), "sour_sulfur_weight_pct_above": str(sulfur_cut),
            "crude_row_count": count, "reported_crude_receipts": str(total), "placeholder_crude_in_region": str(placeholder),
            "unassigned_geography_in_workbook": str(unassigned), "outside_five_districts_in_workbook": str(outside),
            "shares": {key: share_result(classified, total) for key, classified in classes.items()},
            "qualification_asserted": False, "publication_authorized": False}


def quality_as_of(ledger, store, cutoff, period, region, basis, heavy_below_api, sour_above_pct):
    data, receipt = verified_month(ledger, store, cutoff, period)
    result = quality_shares(data, period, region, basis, heavy_below_api, sour_above_pct)
    return dict(result, as_of=cutoff, archive=receipt, availability_basis="FirstFetch")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["summarize", "fetch", "as-of", "quality"])
    parser.add_argument("--period", required=True, metavar="YYYY-MM")
    parser.add_argument("--workbook")
    parser.add_argument("--ledger")
    parser.add_argument("--store")
    parser.add_argument("--as-of")
    parser.add_argument("--region", help="quality population: US (PADD 1–5) or a single PADD")
    parser.add_argument("--basis", choices=("processing", "entry"), help="district basis for quality")
    parser.add_argument("--heavy-below-api", help="strict upper API gravity cut for heavy crude")
    parser.add_argument("--sour-above-pct", help="strict lower sulfur weight percent cut for sour crude")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        quality_args = (args.region, args.basis, args.heavy_below_api, args.sour_above_pct)
        if args.command != "quality" and any(v is not None for v in quality_args):
            unsupported("region, basis and assay thresholds apply only to quality")
        if args.command == "summarize":
            if not args.workbook or any((args.ledger, args.store, args.as_of)):
                unsupported("summarize requires --workbook and --period")
            data = ff.read_bytes(args.workbook)
            result = dict(summarize(data, args.period), blake3=ff.b3(data), availability_basis="LocalWorkbook",
                          source_verified=False)
        else:
            if not args.ledger or not args.store or args.workbook:
                unsupported("archive commands require --ledger, --store and --period")
            if args.command == "fetch":
                if args.as_of is not None:
                    unsupported("as-of applies only to reads")
                result = fetch_input(args.ledger, args.store, args.period)
            elif args.command == "quality":
                result = quality_as_of(args.ledger, args.store, args.as_of, args.period, *quality_args)
            else:
                result = as_of(args.ledger, args.store, args.as_of, args.period)
        print(json.dumps(result, sort_keys=True))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
