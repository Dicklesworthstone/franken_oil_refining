#!/usr/bin/env python3
"""Capture and replay monthly regional refinery product yields from EIA's Petroleum Supply Monthly.

  python scripts/forecast/refinery_yields.py fetch --region 'PADD 3' --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 2
  python scripts/forecast/refinery_yields.py as-of --region 'PADD 3' --start 2026-09 --end 2026-09 --as-of UTC --ledger LEDGER --store STORE --cores 1 --mem-gb 1 --wall-min 1

Yield is percent by volume using EIA's input basis and product-specific adjustments.
The publisher's negative processing gain is also returned as a positive physical gain.

Use calibrate with the as-of arguments and --case model.json to evaluate modeled regional net
production. The JSON object has schema "forl.regional.yield-calibration-case.v1", region,
tolerance_pp (an exact nonnegative string or a mapping by product key including processing_gain),
months (keyed by YYYY-MM), and hindcasts. Each month supplies inputs_kbbl and net_product_kbbl.
The latter must cover all product keys in product_yields_pct. Volumes use exact decimal or
fraction strings in thousand barrels. Each hindcast declares its scored start/end months and
decision timestamp as_of. An empty list represents an exploratory comparison.

For January 2009 onward, inputs_kbbl specifies crude, hydrogen, other_hydrocarbons,
net_unfinished_oils, natural_gas_liquids, fuel_ethanol, other_oxygenates, net_motor_gasoline_blend,
net_aviation_gasoline_blend and renewables_except_ethanol. The first four form the denominator.
Motor gasoline, aviation gasoline and distillate have distinct deductions per EIA. Before 2009,
use crude, net_unfinished_oils, natural_gas_liquids, other_hydrocarbons_and_oxygenates and
net_motor_gasoline_blend for the historical accounting basis. The modeled gain is the sum of
adjusted product outputs less the denominator, as a percentage of that denominator. Calibration
returns exit 3 if any required control exceeds tolerance or lacks a published observation.
"""
import argparse
from decimal import Decimal
from fractions import Fraction
import io
import json
import math
import struct
import sys

import eia_crude_import_totals as geography
import eia_vintages as eia
import eia_workbook_archive as archive
import forl_forecast as ff
import crude_stock_flow as stock

SOURCE = "SRC:EIA-04"
PARSER = "forl.eia.refinery-yields@1"
NOTES = "https://www.eia.gov/dnav/pet/TblDefs/pet_pnp_pct_tbldef2.asp"
URL = "https://www.eia.gov/dnav/pet/xls/PET_PNP_PCT_DC_{}_PCT_M.xls"
AREAS = {"US": ("NUS", "U.S.", "US"),
         **{p: (f"R{i}0", f"{name} ({p})", f"P{i}")
            for i, (p, name) in enumerate(zip(geography.PADDS, geography.AREAS), 1)}}
# Publisher labels and mnemonic stems for the monthly legacy series.
PRODUCTS = {
    "hydrocarbon_gas_liquids": ("EPL0", "Hydrocarbon Gas Liquids"),
    "motor_gasoline": ("GF", "Finished Motor Gasoline"),
    "aviation_gasoline": ("GA", "Aviation Gasoline"),
    "jet_fuel": ("KJ", "Kerosene-Type Jet Fuel"),
    "kerosene": ("KE", "Kerosene"),
    "distillate": ("DI", "Distillate Fuel Oil"),
    "residual_fuel": ("RE", "Residual Fuel Oil"),
    "naphtha_feedstock": ("NF", "Naphtha for Petrochemical Feedstock Use"),
    "other_oils_feedstock": ("OT", "Other Oils for Petrochemical Feedstock Use"),
    "special_naphthas": ("NS", "Special Naphthas"),
    "lubricants": ("LU", "Lubricants"),
    "waxes": ("WX", "Waxes"),
    "petroleum_coke": ("CK", "Petroleum Coke"),
    "asphalt_road_oil": ("AP", "Asphalt and Road Oil"),
    "still_gas": ("SG", "Still Gas"),
    "miscellaneous": ("MS", "Miscellaneous Petroleum Products"),
}
CONTROL = "processing_gain_or_loss"


def columns(region):
    if region not in AREAS:
        eia.unsupported("expected US or a PADD region")
    area, name, suffix = AREAS[region]
    result = {}
    for product, (stem, label) in PRODUCTS.items():
        key = f"M_{stem}_YRY_{area}_PER" if stem == "EPL0" else f"M{stem}RY{suffix}3"
        result[key] = (product, f"{name} Refinery Yield of {label} (Percent)")
    # The published PADD 4 lubricant series has its own legacy identifier.
    # Its processing control also uses the plural geographic label.
    if region == "PADD 4":
        result["MLURY_R40_0"] = result.pop("MLURYP43")
        name = "Rocky Mountains (PADD 4)"
    result[f"MPGRY{suffix}3"] = (CONTROL, f"{name} Refinery Processing Gain (Percent)")
    return result


def source_url(region):
    if region not in AREAS:
        eia.unsupported("expected US or a PADD region")
    return URL.format(AREAS[region][0])


def read_workbook(data, region):
    try:
        import xlrd
    except ImportError:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="Python xlrd is required for EIA XLS files")
    expected = columns(region)
    try:
        book = xlrd.open_workbook(file_contents=data, on_demand=True, logfile=io.StringIO())
        try:
            contents = book.sheet_by_name("Contents")
            sheet = book.sheet_by_name("Data 1")
            title = ("U.S." if region == "US" else region) + " Refinery Yield"
            if (contents.cell_value(2, 1) != title or contents.cell_value(6, 4) != "Monthly"
                    or sheet.cell_value(1, 0) != "Sourcekey"
                    or sheet.cell_value(2, 0) != "Date"):
                eia.unsupported("expected monthly PSM yield source keys and dates")
            keys = sheet.row_values(1)[1:]
            if set(keys) != set(expected) or len(keys) != len(expected):
                eia.unsupported("wrong region, repeated, missing or unexpected PSM yield series")
            for j, key in enumerate(keys, 1):
                if sheet.cell_value(2, j) != expected[key][1]:
                    eia.unsupported("PSM yield label, geographic area or unit differs from its series")
            months = {}
            for i in range(3, sheet.nrows):
                date = sheet.cell(i, 0)
                if date.ctype != xlrd.XL_CELL_DATE:
                    eia.unsupported("expected an Excel monthly date")
                period = xlrd.xldate_as_datetime(date.value, book.datemode).strftime("%Y-%m")
                if period in months:
                    eia.unsupported("repeated PSM yield month")
                row = {}
                for j, key in enumerate(keys, 1):
                    cell = sheet.cell(i, j)
                    if cell.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK):
                        value = None
                    elif cell.ctype == xlrd.XL_CELL_TEXT and cell.value in ("", "-", "--", "NA", "W"):
                        value = None
                    elif cell.ctype == xlrd.XL_CELL_NUMBER and math.isfinite(cell.value):
                        value = Decimal(str(cell.value))
                    else:
                        eia.unsupported("expected a numeric yield or publisher missing marker")
                    row[expected[key][0]] = value
                months[period] = row
            if not months:
                eia.unsupported("PSM yield workbook has no monthly rows")
            return months
        finally:
            book.release_resources()
    except (xlrd.XLRDError, xlrd.compdoc.CompDocError, IndexError, ValueError, OverflowError, struct.error) as exc:
        eia.unsupported(f"unreadable PSM yield workbook ({type(exc).__name__})")


def fetch(ledger, store, region):
    return archive.capture(ledger, store, url=source_url(region), source_id=SOURCE, parser=PARSER,
                           validate=lambda data: read_workbook(data, region))


def number(value):
    return None if value is None else str(value)


def observed_month(period, row):
    products = {k: row.get(k) for k in PRODUCTS}
    control = row.get(CONTROL)
    product_sum = sum(products.values()) if None not in products.values() else None
    # EIA rounds the items separately. Preserve any discrepancy with the separate control.
    residual = None if product_sum is None or control is None else product_sum + control - 100
    return {"period": period, "product_yields_pct": {k: number(v) for k, v in products.items()},
            "published_gain_negative_loss_positive_pct": number(control),
            "processing_gain_pct": number(None if control is None else -control),
            "reported_product_sum_pct": number(product_sum),
            "product_sum_minus_gain_minus_100_pp": number(residual),
            "reported_product_count": sum(v is not None for v in products.values()),
            "yield_basis": "CrudeHydrogenOtherHydrocarbonsNetUnfinished" if period >= "2009-01"
                           else "CrudeAndNetUnfinished"}


def as_of(ledger, store, region, start, end, cutoff):
    first, last = stock.month_number(start), stock.month_number(end)
    if first > last:
        eia.unsupported("yield window must begin on or before its end")
    periods = [f"{n // 12:04}-{n % 12 + 1:02}" for n in range(first, last + 1)]
    data, receipt = archive.select(ledger, store, cutoff, url=source_url(region), source_id=SOURCE, parser=PARSER)
    if end >= receipt["utc"][:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=end, detail="yield month incomplete at capture")
    values = read_workbook(data, region)
    return {"schema": "forl.eia.refinery-yields.v1", "region": region, "as_of": cutoff,
            "source_id": SOURCE, "publisher": "U.S. Energy Information Administration", "definitions_url": NOTES,
            "availability_basis": "FirstFetch", "archive": receipt,
            "months": [observed_month(p, values.get(p, {})) for p in periods]}


MODERN_INPUTS = {"crude", "hydrogen", "other_hydrocarbons", "net_unfinished_oils",
                 "natural_gas_liquids", "fuel_ethanol", "other_oxygenates",
                 "net_motor_gasoline_blend", "net_aviation_gasoline_blend", "renewables_except_ethanol"}
LEGACY_INPUTS = {"crude", "net_unfinished_oils", "natural_gas_liquids",
                 "other_hydrocarbons_and_oxygenates", "net_motor_gasoline_blend"}
GAIN = "processing_gain"
METRICS = (*PRODUCTS, GAIN)


def fields(obj, names, label):
    if not isinstance(obj, dict) or set(obj) != set(names):
        eia.unsupported(f"{label} requires exactly {', '.join(sorted(names))}")


def signed(value):
    if isinstance(value, str) and value.startswith("-"):
        return -stock.exact(value[1:])
    return stock.exact(value)


def model_volumes(period, model):
    """Convert a regional model's monthly net products to the published yield basis."""
    fields(model, ("inputs_kbbl", "net_product_kbbl"), "regional modeled volumes")
    modern = period >= "2009-01"
    fields(model["inputs_kbbl"], MODERN_INPUTS if modern else LEGACY_INPUTS, "modeled refinery inputs")
    fields(model["net_product_kbbl"], PRODUCTS, "modeled net production")
    inputs = {k: (signed(v) if k.startswith("net_") else stock.exact(v)) for k, v in model["inputs_kbbl"].items()}
    net = {k: signed(v) for k, v in model["net_product_kbbl"].items()}
    basis = inputs["crude"] + inputs["net_unfinished_oils"]
    motor_blending = inputs["natural_gas_liquids"] + inputs["net_motor_gasoline_blend"]
    if modern:
        basis += inputs["hydrogen"] + inputs["other_hydrocarbons"]
        motor_blending += inputs["fuel_ethanol"] + inputs["other_oxygenates"]
        net["aviation_gasoline"] -= inputs["net_aviation_gasoline_blend"]
        net["distillate"] -= inputs["renewables_except_ethanol"]
    else:
        motor_blending += inputs["other_hydrocarbons_and_oxygenates"]
    net["motor_gasoline"] -= motor_blending
    if basis <= 0:
        eia.unsupported("modeled EIA yield denominator must be positive")
    net[GAIN] = sum(net.values()) - basis
    return basis, net


def check_windows(windows, end, cutoff):
    if not isinstance(windows, list):
        eia.unsupported("hindcasts must be a list of scored windows and decision cutoffs")
    for h in windows:
        fields(h, ("start", "end", "as_of"), "hindcast")
        a, b = stock.month_number(h["start"]), stock.month_number(h["end"])
        if a > b:
            eia.unsupported("hindcast window ends before it starts")
        try:
            decision = ff.epoch(h["as_of"])
        except (ValueError, TypeError):
            eia.unsupported("hindcast as_of must be a UTC timestamp")
        if (end >= h["start"] or ff.epoch(cutoff) > decision
                or decision > ff.epoch(h["start"] + "-01T00:00:00Z")):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="observation",
                             detail="calibration must precede every scored window and be visible at each decision")


def evaluate(report, case):
    fields(case, ("schema", "region", "tolerance_pp", "months", "hindcasts"), "yield calibration case")
    if case["schema"] != "forl.regional.yield-calibration-case.v1" or case["region"] != report["region"]:
        eia.unsupported("calibration requires the same regional product slate and case schema")
    observed = report["months"]
    first, last = observed[0]["period"], observed[-1]["period"]
    check_windows(case["hindcasts"], last, report["as_of"])
    if isinstance(case["tolerance_pp"], str):
        tolerance = dict.fromkeys(METRICS, stock.exact(case["tolerance_pp"]))
    else:
        fields(case["tolerance_pp"], METRICS, "tolerances in percentage points")
        tolerance = {k: stock.exact(v) for k, v in case["tolerance_pp"].items()}
    periods = [row["period"] for row in observed]
    fields(case["months"], periods, "modeled months")
    results, outside, unavailable = [], [], []
    for row in observed:
        period = row["period"]
        basis, volumes = model_volumes(period, case["months"][period])
        measurement = dict(row["product_yields_pct"], processing_gain=row["processing_gain_pct"])
        comparisons = {}
        for k in METRICS:
            prediction = 100 * volumes[k] / basis
            published = measurement[k]
            delta = None if published is None else prediction - Fraction(published)
            if delta is None:
                verdict = "Unavailable"
                unavailable.append([period, k])
            elif abs(delta) > tolerance[k]:
                verdict = "OutsideTolerance"
                outside.append([period, k])
            else:
                verdict = "WithinTolerance"
            comparisons[k] = {"modeled_pct": str(prediction), "observed_pct": published,
                              "residual_pp": number(delta), "tolerance_pp": str(tolerance[k]), "status": verdict}
        results.append({"period": period, "yield_basis": row["yield_basis"], "modeled_yield_base_kbbl": str(basis),
                        "comparisons": comparisons})
    verdict = "OutsideTolerance" if outside else ("IncompleteCoverage" if unavailable else "WithinTolerance")
    identity = {"region": report["region"], "start": first, "end": last, "as_of": report["as_of"],
                "source_blake3": report["archive"]["blake3"], "periods": periods}
    return {"schema": "forl.regional.yield-calibration.v1", "status": verdict, "region": report["region"],
            "case_blake3": ff.b3(ff.canonical(case)), "window": identity, "window_blake3": ff.b3(ff.canonical(identity)),
            "source_id": SOURCE, "archive": report["archive"], "hindcasts": case["hindcasts"],
            "months": results, "outside_tolerance": outside, "unavailable": unavailable,
            "gate_eligible_for_site_claim": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for cmd in ("fetch", "as-of", "calibrate"):
        p = commands.add_parser(cmd)
        p.add_argument("--region", choices=AREAS, required=True)
        for flag in ("ledger", "store"):
            p.add_argument("--" + flag, required=True)
        if cmd == "calibrate":
            p.add_argument("--case", required=True)
        if cmd != "fetch":
            for flag in ("start", "end", "as-of"):
                p.add_argument("--" + flag, required=True)
        for flag in ("cores", "mem-gb", "wall-min"):
            p.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "fetch":
            result = fetch(args.ledger, args.store, args.region)
        else:
            result = as_of(args.ledger, args.store, args.region, args.start, args.end, args.as_of)
        if args.command == "calibrate":
            result = evaluate(result, stock.read_case(args.case))
        print(json.dumps(result, sort_keys=True))
        return 3 if args.command == "calibrate" and result["status"] != "WithinTolerance" else 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
