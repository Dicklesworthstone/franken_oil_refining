#!/usr/bin/env python3
"""Allocate a regional month's refinery crude charge among declared model cohorts.

Run regional_runs.py --case CASE.json --cores 1 --mem-gb 1 --wall-min 1.
For an inventory-linked sequence use a regional-run-window.v1 case. Each
month supplies period, regional_charge and the same ordered cohorts.
With regional_control_source, set charge_digest and/or stock_digest plus
as_of, use "from_psm" for the corresponding regional_charge or regional_stocks,
and pass the ledger/store from eia_refinery_controls.py. Volumes are thousand
barrels for the reporting month. A runnable two-month example is in
tests/fixtures/regional_runs/inventory_constrained_fit.json. Each capacity is barrels
per calendar day, with an explicit utilization ceiling. Optional proxy rows
relate average charge (thousand barrels/day) to a signal by
observed = intercept + slope * rate. Weights scale squared errors. All inputs
are exact strings. Cohort positions identify scenarios, never observed sites.
"""
import argparse
import calendar
from dataclasses import dataclass
from fractions import Fraction
import json
import math
import sys

import crude_stock_flow as stock
import eia_vintages as eia
import forl_forecast as ff

SCHEMA = "forl.regional-run-month.v1"
OTHER = tuple(f for f in stock.FLOWS if f != "charge")
BASE = {"capacity_bbl_per_calendar_day", "utilization_ceiling", "opening_stock", "closing_stock", *OTHER}
ZERO = Fraction(0)


def signed(value):
    if isinstance(value, str) and value.startswith("-"):
        return -stock.exact(value[1:])
    return stock.exact(value)


def period_days(period):
    day = eia.period_date(period, "monthly")
    return calendar.monthrange(day.year, day.month)[1]


@dataclass
class Cohort:
    physical: dict
    opening: stock.Bounds
    closing: stock.Bounds
    signed: dict
    other: stock.Bounds
    feasible: stock.Bounds | None
    implied: stock.Bounds
    capacity: Fraction
    proxies: tuple


def cohort_input(row, period, days, region):
    if not isinstance(row, dict) or set(row) - {"proxies"} != BASE:
        eia.unsupported("each cohort requires calendar-day capacity, utilization ceiling, stocks and non-charge flows")
    cap = stock.exact(row["capacity_bbl_per_calendar_day"]) * stock.exact(row["utilization_ceiling"]) * days / 1000
    month = {k: row[k] for k in OTHER}
    month.update(period=period, closing_stock=row["closing_stock"], charge=["0", str(cap)])
    physical = {"schema": stock.SCHEMA, "unit": stock.UNIT, "region": region,
                "months": [month], "opening_stock": row["opening_stock"]}
    opening, ((_, closing, flows, _),) = stock.check_case(physical)
    net = stock.ZERO
    for name in OTHER:
        net = net.plus(flows[name])
    reachable = opening.plus(net).minus(closing)
    feasible = reachable.intersect(stock.Bounds(ZERO, cap))
    return Cohort(physical, opening, closing, flows, net, feasible, reachable, cap, proxy_terms(row.get("proxies", [])))


def proxy_terms(rows):
    if not isinstance(rows, list):
        eia.unsupported("proxies must be a list")
    a = b = ZERO
    terms = []
    for p in rows:
        if not isinstance(p, dict) or set(p) != {"slope", "intercept", "observed", "weight"}:
            eia.unsupported("each proxy requires slope, intercept, observed and weight")
        slope, offset, observed = (signed(p[key]) for key in ("slope", "intercept", "observed"))
        weight = stock.exact(p["weight"])
        if not slope or not weight:
            eia.unsupported("a proxy requires a nonzero slope and positive weight")
        a += weight * slope ** 2
        b += weight * slope * (observed - offset)
        terms.append((slope, offset, observed, weight))
    return a, b, terms


def distribute(target, boxes):
    """Choose one point in a box on the required sum plane in input order."""
    remaining = target - sum(p.low for p in boxes)
    result = []
    for p in boxes:
        extra = min(remaining, p.high - p.low)
        result.append(p.low + extra)
        remaining -= extra
    return result


def clamp(x, p):
    return min(p.high, max(p.low, x))


def fit_rates(target, boxes, proxies):
    # A common multiplier shifts each quadratic's optimum until their sum
    # matches the control. Unmeasured cohorts have zero marginal cost.
    anchored = [i for i, (a, _, _) in enumerate(proxies) if a]
    free = [i for i, (a, _, _) in enumerate(proxies) if not a]
    free_boxes = [boxes[i] for i in free]
    free_min, free_max = sum(p.low for p in free_boxes), sum(p.high for p in free_boxes)
    def measured(shift):
        return [clamp((proxies[i][1] + shift) / proxies[i][0], boxes[i]) for i in anchored]
    best = measured(ZERO)
    free_target = clamp(target - sum(best), stock.Bounds(free_min, free_max))
    required = target - free_target
    if sum(best) != required:
        breaks = sorted({proxies[i][0] * limit - proxies[i][1] for i in anchored
                         for limit in (boxes[i].low, boxes[i].high)})
        # Piecewise-linear response; binary search for the bracketing segment,
        # then interpolate with exact rationals.
        low, high = 0, len(breaks) - 1
        while high - low > 1:
            mid = (low + high) // 2
            if sum(measured(breaks[mid])) < required:
                low = mid
            else:
                high = mid
        left, right = breaks[low], breaks[high]
        lo_total, hi_total = sum(measured(left)), sum(measured(right))
        shift = left if lo_total == hi_total else left + (right-left)*(required-lo_total)/(hi_total-lo_total)
        best = measured(shift)
    rates = dict(zip(anchored, best))
    rates.update(zip(free, distribute(free_target, free_boxes)))
    return [rates[i] for i in range(len(boxes))]


def solve(case):
    fields = {"schema", "period", "region", "unit", "regional_charge", "cohorts"}
    if not isinstance(case, dict) or set(case) != fields or case["schema"] != SCHEMA:
        eia.unsupported("expected a regional-run-month.v1 case with period, region, unit, regional_charge and cohorts")
    region, period, rows = case["region"], case["period"], case["cohorts"]
    if (not isinstance(region, str) or region not in stock.REGIONS or case["unit"] != stock.UNIT
            or not isinstance(rows, list) or not rows):
        eia.unsupported("expected a US or PADD month in thousand barrels with at least one model cohort")
    days, control = period_days(period), stock.exact(case["regional_charge"])
    physical, boxes = [], []
    result = {"schema": "forl.regional-run-fit.v1", "case_digest": ff.b3(ff.canonical(case)),
              "region": region, "period": period, "days": days, "unit": stock.UNIT,
              "regional_charge": str(control), "evidence_class": "InferredFromAggregates",
              "gate_eligible_for_site_claim": False}
    inputs = [cohort_input(row, period, days, region) for row in rows]
    proxies = [c.proxies for c in inputs]
    for index, cohort in enumerate(inputs):
        if cohort.feasible is None:
            return dict(result, status="Infeasible", reason="CohortStockAndCapacityConflict", cohort_index=index,
                        charge_implied_by_stock_and_flows=cohort.implied.record(), capacity_volume=str(cohort.capacity))
        boxes.append(cohort.feasible)
        physical.append(cohort.physical)
    total = stock.Bounds(sum(p.low for p in boxes), sum(p.high for p in boxes))
    if not total.low <= control <= total.high:
        return dict(result, status="Infeasible", reason="RegionalChargeOutsideFeasibleRange",
                    feasible_regional_charge=total.record(), discrepancy_volume=str(abs(clamp(control, total)-control)))
    rate_boxes = [stock.Bounds(p.low / days, p.high / days) for p in boxes]
    rates = fit_rates(control / days, rate_boxes, proxies)
    objective, cohorts = ZERO, []
    for index, (model, box, rate, (_, _, terms)) in enumerate(zip(physical, boxes, rates, proxies)):
        volume = rate * days
        model["months"][0]["charge"] = str(volume)
        witness = stock.reconcile(model)["months"][0]["feasible_path"]
        bounds = stock.Bounds(max(box.low, control - (total.high - box.high)),
                              min(box.high, control - (total.low - box.low)))
        residuals = [offset + slope * rate - observed for slope, offset, observed, _ in terms]
        objective += sum(weight * error**2 for (*_, weight), error in zip(terms, residuals))
        cohorts.append({"cohort_index": index, "feasible_charge": bounds.record(), "selected_charge": str(volume),
                        "average_thousand_barrels_per_day": str(rate), "stock_flow_witness": witness,
                        "proxy_residuals": [str(r) for r in residuals]})
    return dict(result, status="Feasible", cohorts=cohorts, weighted_squared_error=str(objective),
                fit_basis="DeclaredAffineProxies" if any(x[2] for x in proxies) else "FeasibleWitnessOnly")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", required=True)
    parser.add_argument("--ledger", help="directory containing the observed EIA workbook ledger")
    parser.add_argument("--store", help="content-addressed directory holding the pinned workbook bytes")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        original = case = stock.read_case(args.case)
        evidence = None
        if isinstance(case, dict) and "regional_control_source" in case:
            from regional_run_controls import resolve
            case, evidence = resolve(case, args.ledger, args.store)
        elif args.ledger or args.store:
            eia.unsupported("ledger and store arguments require a regional_control_source")
        if isinstance(case, dict) and case.get("schema") == "forl.regional-run-window.v1":
            import regional_run_window
            result = regional_run_window.solve(case)
        else:
            result = solve(case)
        if evidence is not None:
            result["physical_case_digest"] = result["case_digest"]
            result["case_digest"] = ff.b3(ff.canonical(original))
            result["regional_control_source"] = evidence
        print(json.dumps(result, sort_keys=True))
        return 0 if result["status"] == "Feasible" else 3
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
