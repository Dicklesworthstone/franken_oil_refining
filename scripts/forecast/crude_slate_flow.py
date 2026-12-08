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
"""
import argparse
import itertools
import json
import math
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


def solve(case):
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


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--"+flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = solve(stock.read_case(args.case))
        print(json.dumps(result, sort_keys=True))
        return 0 if result["status"] == "Feasible" else 3
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
