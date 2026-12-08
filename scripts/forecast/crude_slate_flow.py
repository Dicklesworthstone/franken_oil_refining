#!/usr/bin/env python3
"""Infer the imported and domestic crude charged and held by a region across months.

Run crude_slate_flow.py --case CASE.json --cores 1 --mem-gb 1 --wall-min 1.
The case schema is forl.crude.slate-flow-case.v1. Declare region, unit (thousand
barrels), assays keyed by imported and domestic (api_gravity, sulfur_percent),
and absolute tolerances in api_degrees and sulfur_percentage_points.

Opening_stock and each closing_stock contain a known total volume and optional
bounds on imported volume. Each month declares period, charge, quality
(api_gravity and sulfur_percent, null for missing), and two origin flow objects.
Imported has delivered_imports, transfers_in, transfers_out and losses. Domestic
has domestic_receipts, transfers_in, transfers_out and losses. Enter each flow as
an exact nonnegative string or [low, high] string pair. A single feasible_path
ties all months and both origins together. Individual ranges are sharp marginal
projections over that same window. Assays are assumed constant within each
origin, and applying reported receipts-or-inputs quality to charge is explicit.
For uncertainty about domestic quality, use assays.domestic.candidates, a list
of objects with unique id, api_gravity and sulfur_percent. Each candidate must
fit the complete window. The report retains the possible domestic receipt
intervals and the complete feasible flows conditional on each admitted assay.

For archived controls, add --ledger DIR --store DIR and a sources object with
one as_of timestamp. Each named charge, quality or stocks source declares the
EIA query url and blake3. Use "from_psm" for each archived charge or quality,
and "from_refinery_stocks" for opening and closing total stocks. The optional
customs and company_imports specifications take the same fields as stock-flow
sources, with as_of supplied by the parent sources object. Mark each imported
delivered_imports "from_customs" or "from_company_coverage" respectively.
To use the public XLS controls from eia_refinery_controls.py, place a metric-to-
BLAKE3 mapping under sources.refinery_workbooks and use the same PSM markers.
"""
import argparse
import copy
import itertools
import json
import math
import re
import sys
from fractions import Fraction

import crude_stock_flow as stock
import eia_vintages as eia
import forl_forecast as ff
import refinery_quality as quality


SCHEMA = "forl.crude.slate-flow-case.v1"
ORIGINS = ("imported", "domestic")
RECEIPTS = {"imported": "delivered_imports", "domestic": "domestic_receipts"}
UNIT_SHARE = stock.Bounds(Fraction(0), Fraction(1))


def fields(value, keys, what):
    if not isinstance(value, dict) or set(value) != set(keys):
        eia.unsupported(f"{what} requires {', '.join(sorted(keys))}")


def inventory(value):
    if not isinstance(value, dict) or set(value) not in ({"total"}, {"total", "imported"}):
        eia.unsupported("stock requires a known total and optional imported volume bounds")
    total = stock.exact(value["total"])
    available = stock.Bounds(Fraction(0), total)
    imported = stock.bounds(value["imported"]).intersect(available) if "imported" in value else available
    if imported is None:
        eia.unsupported("imported stock bounds lie outside total stock")
    return total, imported


def origin_flows(month, origin):
    raw = month[origin]
    keys = (RECEIPTS[origin], "transfers_in", "transfers_out", "losses")
    fields(raw, keys, f"{origin} monthly flows")
    signed = {}
    net = stock.ZERO
    for key in keys:
        term = stock.bounds(raw[key])
        signed[key] = term if key in stock.IN else term.negate()
        net = net.plus(signed[key])
    return signed, net


def share_band(month, assays, tolerances):
    observed = month["quality"]
    fields(observed, quality.PROPERTIES, "monthly quality")
    # Validate observations with the same physical domains as the two assays.
    checked = {k: "0" if v is None else v for k, v in observed.items()}
    quality.declared_assay(checked)
    return quality.solve_share(observed, tolerances, assays, UNIT_SHARE)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def vertices(faces):
    """Exact vertices of a bounded 3D polytope, including points and flat faces."""
    points = set()
    for (a, u), (b, v), (c, w) in itertools.combinations(faces, 3):
        bc = cross(b, c)
        determinant = dot(a, bc)
        if determinant == 0:
            continue
        ca, ab = cross(c, a), cross(a, b)
        p = tuple(Fraction(x*u + y*v + z*w, determinant) for x, y, z in zip(bc, ca, ab))
        if p not in points and all(dot(row, p) <= rhs for row, rhs in faces):
            points.add(p)
    return sorted(points)


def box(axis, interval):
    return [(axis, interval.high), (tuple(-c for c in axis), -interval.low)]


def interval(values):
    values = list(values)
    return stock.Bounds(min(values), max(values))


def local_balance(month, total_change, assays, tolerances):
    charge = stock.bounds(month["charge"])
    share, by_property = share_band(month, assays, tolerances)
    flows = {origin: origin_flows(month, origin) for origin in ORIGINS}
    # Coordinates are total charge Q, imported charge C, and change in imported
    # inventory D. Imported net supply is D+C. Domestic net supply is the total
    # change plus Q minus D+C. These are affine even at zero throughput.
    faces = box((1, 0, 0), charge) + box((0, 1, 1), flows["imported"][1])
    domestic = flows["domestic"][1]
    faces += box((1, -1, -1), stock.Bounds(domestic.low-total_change, domestic.high-total_change))
    if share is None:
        # Contradictory assays disallow a positive charge. A shutdown still has
        # no charged blend to compare even if receipts-based quality is reported.
        faces += box((1, 0, 0), stock.ZERO) + box((0, 1, 0), stock.ZERO)
    else:
        faces += [((share.low, -1, 0), 0), ((-share.high, 1, 0), 0)]
    return faces, flows, by_property


def inventory_report(total, imported):
    return {"total": str(total), "imported": imported.record(),
            "domestic": stock.Bounds(total-imported.high, total-imported.low).record()}


def monthly_result(row, previous, following, imported_opening, declared_assays):
    period, before_total, after_total, faces, flows, by_property, movement = row
    delta = movement.intersect(following.minus(previous))
    points = vertices(faces + box((0, 0, 1), delta))
    low = min(points, key=lambda p: p[2])
    high = max(points, key=lambda p: p[2])
    imported_closing = max(following.low, imported_opening + movement.low)
    shift = imported_closing - imported_opening
    t = (shift - low[2]) / (high[2] - low[2]) if high[2] != low[2] else 0
    q, c, d = (a + t*(b-a) for a, b in zip(low, high))
    result = {"period": period, "opening_stock": inventory_report(before_total, previous),
              "closing_stock": inventory_report(after_total, following),
              "charge": interval(p[0] for p in points).record(),
              "quality_only_imported_share_by_property": by_property}
    positive = [p for p in points if p[0] > 0]
    # The ratio C/Q of any positive charge is a convex combination of ratios
    # at positive-throughput vertices, weighted by their throughput.
    result["imported_share_of_positive_charge"] = interval(p[1]/p[0] for p in positive).record() if positive else None
    witness = {}
    for origin in ORIGINS:
        imported = origin == "imported"
        def net(p):
            return p[1]+p[2] if imported else after_total-before_total + p[0]-p[1]-p[2]
        net_range = interval(net(p) for p in points)
        signed, declared = flows[origin]
        ranges, path = stock.flows_at_change(signed, declared, net_range, net((q, c, d)))
        charge_range = interval(p[1] if imported else p[0]-p[1] for p in points)
        result[origin] = {"charge": charge_range.record(), **{k: v.record() for k, v in ranges.items()}}
        witness[origin] = {"opening_stock": str(imported_opening if imported else before_total-imported_opening),
                           **path, "charge": str(c if imported else q-c),
                           "closing_stock": str(imported_closing if imported else after_total-imported_closing)}
    _, gravity, sulfur, _ = quality.pooled_quality([dict(declared_assays[k], charge=witness[k]["charge"]) for k in ORIGINS])
    result["feasible_path"] = dict(witness, charge=str(q), api_gravity=str(gravity) if gravity is not None else None,
                                   sulfur_percent=str(sulfur) if sulfur is not None else None)
    return result, imported_closing


def fixed_slate(case):
    fields(case, ("schema", "region", "unit", "assays", "tolerances", "opening_stock", "months"), "slate flow case")
    if case["schema"] != SCHEMA or case["region"] not in tuple(stock.REGIONS) or case["unit"] != stock.UNIT:
        eia.unsupported("expected a regional two-origin slate flow case in thousand barrels")
    fields(case["assays"], ORIGINS, "origin assays")
    assays = []
    for origin in ORIGINS:
        fields(case["assays"][origin], quality.PROPERTIES, f"{origin} assay")
        api, sulfur = quality.declared_assay(case["assays"][origin])
        assays.append((Fraction("141.5") / (Fraction("131.5") + api), sulfur))
    fields(case["tolerances"], ("api_degrees", "sulfur_percentage_points"), "quality tolerances")
    tolerances = {k: stock.exact(v) for k, v in case["tolerances"].items()}
    if not isinstance(case["months"], list) or not case["months"]:
        eia.unsupported("supply at least one balance month")
    total, opening = inventory(case["opening_stock"])
    stocks = [opening]
    rows = []
    previous_period = None
    report = {"schema": "forl.crude.slate-flow-result.v1", "region": case["region"], "unit": stock.UNIT,
              "case_digest": ff.b3(ff.canonical(case)), "evidence_class": "InferredFromAggregates",
              "gate_eligible": False, "assays": case["assays"], "tolerances": case["tolerances"],
              "quality_comparison_basis": "AssumeReportedQualityRepresentsCharge"}
    for month in case["months"]:
        fields(month, ("period", "closing_stock", "charge", "quality", *ORIGINS), "balance month")
        number = stock.month_number(month["period"])
        if previous_period is not None and number != previous_period+1:
            eia.unsupported("slate flow months must be consecutive and increasing")
        previous_period = number
        after_total, closing = inventory(month["closing_stock"])
        faces, flows, by_property = local_balance(month, after_total-total, assays, tolerances)
        points = vertices(faces)
        if not points:
            return dict(report, status="Infeasible", first_infeasible_month=month["period"],
                        reason="IncompatibleMonthlyFlowsChargeOrQuality", quality_only_imported_share_by_property=by_property)
        movement = interval(p[2] for p in points)
        reachable = stocks[-1].plus(movement)
        feasible = reachable.intersect(closing)
        if feasible is None:
            return dict(report, status="Infeasible", first_infeasible_month=month["period"],
                        reason="IncompatibleImportedInventory", reachable_imported_stock=reachable.record(),
                        declared_imported_stock=closing.record())
        stocks.append(feasible)
        rows.append((month["period"], total, after_total, faces, flows, by_property, movement))
        total = after_total

    # The one inter-month state is imported inventory; domestic inventory is
    # its known total minus that amount. Convex local feasible sets project to
    # complete intervals, so the reverse pass enforces all later observations.
    for i in reversed(range(len(rows))):
        stocks[i] = stocks[i].intersect(stocks[i+1].minus(rows[i][-1]))
    months = []
    current = stocks[0].low
    for i, row in enumerate(rows):
        result, current = monthly_result(row, stocks[i], stocks[i+1], current, case["assays"])
        months.append(result)
    return dict(report, status="Feasible", months=months)


def receipt_union(ranges):
    """Keep holes between marginal volumes admitted by different assays."""
    pieces = []
    for low, high in sorted((Fraction(b["min"]), Fraction(b["max"])) for b in ranges):
        if pieces and low <= pieces[-1].high:
            pieces[-1] = stock.Bounds(pieces[-1].low, max(high, pieces[-1].high))
        else:
            pieces.append(stock.Bounds(low, high))
    return [piece.record() for piece in pieces]


def solve(case):
    assays = case.get("assays") if isinstance(case, dict) else None
    domestic = assays.get("domestic") if isinstance(assays, dict) else None
    if not isinstance(domestic, dict) or "candidates" not in domestic:
        return fixed_slate(case)
    fields(domestic, ("candidates",), "uncertain domestic assay")
    candidates = domestic["candidates"]
    if not isinstance(candidates, list) or not candidates:
        eia.unsupported("supply at least one declared domestic assay candidate")
    outcomes = {}
    for candidate in candidates:
        fields(candidate, ("id", *quality.PROPERTIES), "domestic assay candidate")
        label = candidate["id"]
        if not isinstance(label, str) or not label.strip() or label in outcomes:
            eia.unsupported("domestic assay candidate identifiers must be distinct nonempty strings")
        assay = {k: candidate[k] for k in quality.PROPERTIES}
        outcomes[label] = fixed_slate(dict(case, assays=dict(assays, domestic=assay)))
    feasible = [label for label, result in outcomes.items() if result["status"] == "Feasible"]
    result = {"schema": "forl.crude.slate-flow-assay-set.v1", "case_digest": ff.b3(ff.canonical(case)),
              "region": case["region"], "unit": stock.UNIT, "evidence_class": "InferredFromAggregates",
              "gate_eligible": False, "assay_basis": "OneDeclaredDomesticAssayAcrossAllMonths",
              "quality_comparison_basis": "AssumeReportedQualityRepresentsCharge",
              "feasible_domestic_assays": feasible, "conditional_results": outcomes}
    if not feasible:
        return dict(result, status="Infeasible",
                    first_infeasible_month=max(r["first_infeasible_month"] for r in outcomes.values()))
    months = [{"period": m["period"], "admissible_domestic_receipts": receipt_union(
        outcomes[label]["months"][i]["domestic"]["domestic_receipts"] for label in feasible)}
              for i, m in enumerate(case["months"])]
    return dict(result, status="Feasible", months=months)


SOURCE_FIELDS = {"quality": {"url", "blake3"}, "charge": {"url", "blake3"}, "stocks": {"url", "blake3"},
                 "customs": {"url", "blake3", "lag_weights"},
                 "company_imports": {"company_digests", "aggregate_digest", "lag_weights", "refinery_share"}}


def replace_marker(obj, key, marker, value):
    if not isinstance(obj, dict) or obj.get(key) != marker:
        eia.unsupported(f"archive-backed {key} must be declared as {marker}")
    obj[key] = value


def apply_refinery_workbooks(pins, physical, ledger, store, cutoff, periods):
    import eia_refinery_controls as controls

    if (not isinstance(pins, dict) or not pins or not set(pins) <= controls.METRICS.keys()
            or ("api_gravity" in pins) != ("sulfur_percent" in pins)):
        eia.unsupported("pin charge, stocks or both refinery quality workbooks")
    if any(not isinstance(v, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", v) for v in pins.values()):
        eia.unsupported("refinery workbook controls require individual BLAKE3 payload digests")
    observations = {}
    for key, digest in pins.items():
        start = periods[0]
        if key == "stocks":
            year, month = divmod(stock.month_number(start)-1, 12)
            if year < 1:
                eia.unsupported("stock control requires a supported prior month")
            start = f"{year:04}-{month+1:02}"
        observations[key] = controls.select(ledger, store, cutoff, physical["region"], start, periods[-1], key, digest)
    def volume(metric, period):
        row = observations[metric]["months"][period]
        if row["value"] is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period,
                             detail=f"{metric} volume unavailable ({row['status']})")
        return row["value"]
    if "stocks" in pins:
        prior = min(observations["stocks"]["months"])
        replace_marker(physical.get("opening_stock"), "total", "from_refinery_stocks", volume("stocks", prior))
    for period, m in zip(periods, physical["months"]):
        if "stocks" in pins:
            replace_marker(m.get("closing_stock"), "total", "from_refinery_stocks", volume("stocks", period))
        if "charge" in pins:
            replace_marker(m, "charge", "from_psm", volume("charge", period))
        if "api_gravity" in pins:
            replace_marker(m, "quality", "from_psm", {k: observations[k]["months"][period]["value"] for k in quality.PROPERTIES})
    return observations


def archive_case(case, ledger, store):
    """Replay each pinned control once, then solve using the resolved physical observations."""
    if not ledger or not store:
        eia.unsupported("sources require both --ledger and --store")
    sources = case["sources"]
    if not isinstance(sources, dict) or "as_of" not in sources or not 1 < len(sources):
        eia.unsupported("sources requires a common as_of and at least one pinned source")
    active = {k: v for k, v in sources.items() if k != "as_of"}
    if not set(active) <= (SOURCE_FIELDS.keys() | {"refinery_workbooks"}) or {"company_imports", "customs"} <= active.keys():
        eia.unsupported("unknown source or overlapping regional import controls")
    for key, spec in active.items():
        if key != "refinery_workbooks":
            fields(spec, SOURCE_FIELDS[key], key)
    pins = active.get("refinery_workbooks", {})
    if not isinstance(pins, dict):
        eia.unsupported("refinery_workbooks requires metric-to-digest pins")
    if any(key in pins and api in active for key, api in
           (("charge", "charge"), ("stocks", "stocks"), ("api_gravity", "quality"), ("sulfur_percent", "quality"))):
        eia.unsupported("a regional measure must select just one API or workbook control")
    if active.get("company_imports", {}).get("refinery_share") == "infer":
        eia.unsupported("joint slate replay requires a declared refinery-bound share for company imports")
    cutoff = sources["as_of"]
    stock.decision_cutoff({"as_of": cutoff})
    physical = copy.deepcopy({k: v for k, v in case.items() if k != "sources"})
    if physical.get("region") not in tuple(stock.REGIONS):
        eia.unsupported("archive controls require a supported refinery region")
    months = physical.get("months")
    if not isinstance(months, list) or not months or any(not isinstance(m, dict) or "period" not in m for m in months):
        eia.unsupported("archive-backed cases require contiguous balance months")
    periods = [m["period"] for m in months]
    if quality.month_window(periods[0], periods[-1], cutoff) != periods:
        eia.unsupported("archive-backed periods must be contiguous, unique and complete by cutoff")
    region = physical["region"]
    flat = {"region": region, "months": [{"period": p} for p in periods]}
    evidence = {}
    for key, spec in active.items():
        if key == "refinery_workbooks":
            evidence[key] = apply_refinery_workbooks(spec, physical, ledger, store, cutoff, periods)
            continue
        source = dict(spec, as_of=cutoff)
        if key == "company_imports":
            evidence[key] = stock.apply_company_imports(source, flat, ledger, store)
        else:
            source_id = "SRC:EIA-09" if key == "customs" else quality.SOURCE
            snap = stock.pinned_capture(source, source_id, ledger, store)
            if key == "quality":
                series, rows = quality.quality_rows(region, spec["url"], snap, periods)
                evidence[key] = {"source_id": source_id, "archive": snap["archive"], "series": series,
                                 "basis": "EIA810DomesticAndForeignCrudeReceiptsOrInputs", "months": rows}
                for m, observed in zip(months, rows):
                    replace_marker(m, "quality", "from_psm", {k: observed[k] for k in quality.PROPERTIES})
            elif key == "charge":
                evidence[key] = stock.apply_charge(source, flat, snap)
                for m, row in zip(months, flat["months"]):
                    replace_marker(m, "charge", "from_psm", row["charge"])
            elif key == "stocks":
                evidence[key] = stock.apply_refinery_stocks(source, flat, snap)
                replace_marker(physical.get("opening_stock"), "total", "from_refinery_stocks", flat["opening_stock"])
                for m, row in zip(months, flat["months"]):
                    replace_marker(m.get("closing_stock"), "total", "from_refinery_stocks", row["closing_stock"])
            else:
                evidence[key] = stock.apply_customs(source, flat, snap)
        if key in ("customs", "company_imports"):
            marker = "from_customs" if key == "customs" else "from_company_coverage"
            for m, row in zip(months, flat["months"]):
                replace_marker(m.get("imported"), "delivered_imports", marker, row["delivered_imports"])
    result = solve(physical)
    result["resolved_case_digest"] = result["case_digest"]
    result.update(case_digest=ff.b3(ff.canonical(case)), as_of=cutoff, sources=evidence)
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", required=True)
    parser.add_argument("--ledger")
    parser.add_argument("--store")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--"+flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        case = stock.read_case(args.case)
        if isinstance(case, dict) and "sources" in case:
            result = archive_case(case, args.ledger, args.store)
        else:
            if args.ledger or args.store:
                eia.unsupported("archive arguments require pinned sources")
            result = solve(case)
        print(json.dumps(result, sort_keys=True))
        return 0 if result["status"] == "Feasible" else 3
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
