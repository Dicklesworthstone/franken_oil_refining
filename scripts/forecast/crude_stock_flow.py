#!/usr/bin/env python3
"""Reconcile monthly regional crude inventories, receipts, transfers, charge and losses.

Run: python scripts/forecast/crude_stock_flow.py --case CASE.json --cores 1 --mem-gb 1 --wall-min 1

A case declares region ("US" or "PADD 1" through "PADD 5"), unit ("thousand barrels"),
opening_stock and contiguous months. Each month declares period, closing_stock,
delivered_imports, domestic_receipts, transfers_in, transfers_out, charge and losses.
Quantities are nonnegative exact strings ("2.5" or "5/2") or inclusive [low, high]
pairs of strings. Every flow is a monthly volume at the same regional boundary.
See tests/fixtures/crude_stock_flow/turnaround.json for a complete synthetic case.

To use a captured EIA-09 refinery PADD query, supply --ledger and --store,
set delivered_imports to "from_customs" in each month, and add a customs_source
object with url, as_of (UTC), blake3 (the EIA capture receipt's digest) and
lag_weights. For example ["3/4", "1/4"] assigns three quarters of each customs
month's volume to that month and one quarter to the next. The capture must
include each contributing month, including history before the balance window.
Lag weights are assumptions. Observed customs volumes and modeled deliveries
are reported separately. Query EIA-09 with CTY and WORLD origins together.

For a PADD balance backed by the company file and the published processing
district import total, use company_import_source and set delivered_imports
to "from_company_coverage" in each month. Declare as_of, company_digests (a
YYYY-MM to BLAKE3 mapping for each contributing month), aggregate_digest (the
processing-area workbook), lag_weights and refinery_share (an exact string
in [0,1] or "infer"). With "infer", the solver bounds one constant share across
the entire balance window and returns a physical path at each feasible endpoint.
Aggregate import volumes include crude imported for SPR storage.
The declared share translates processing-district volumes into an assumed
refinery-bound quantity before lagging them into modeled deliveries. Company
coverage discrepancies and unknown geography stay unallocated.

To use observed refinery crude charge, set charge to "from_psm" in every month
and add charge_source with url, as_of and blake3 for a captured SRC:EIA-04
petroleum/pnp/inpt2 monthly query (data[0]=value). The regional volume series
is MCRRO_NUS_1 nationally or MCRRO_R10_1 through MCRRO_R50_1 by PADD.
For end-of-month crude held at refineries, set opening_stock and all closing_stock
fields to "from_refinery_stocks". Add stock_source with the same three fields
using a monthly petroleum/stoc/typ or petroleum/stoc/ref capture (MCRRSUS1, or MCRRSP11 through
MCRRSP51). Include the month before the window. All archive sources share one
cutoff. Other flows retain their declared bounds. Net supply excluding charge
combines receipts and transfers in, less transfers out and losses.

The model finds the feasible marginal range of each quantity across the entire
window and returns one jointly feasible path. A contradiction reports the first
impossible month with the reachable and required inventory intervals. Independently
selecting the extreme of each marginal range need not give one feasible path.
"""
import argparse
import calendar
from dataclasses import dataclass
from fractions import Fraction
import json
import math
import re
import sys

import eia_vintages as eia
import forl_forecast as ff


SCHEMA = "forl.crude.stock-flow-case.v1"
UNIT = "thousand barrels"
IN = ("delivered_imports", "domestic_receipts", "transfers_in")
OUT = ("charge", "transfers_out", "losses")
FLOWS = IN + OUT
REGIONS = {"US", *(f"PADD {i}" for i in range(1, 6))}


@dataclass(frozen=True)
class Bounds:
    low: Fraction
    high: Fraction

    def plus(self, other):
        return Bounds(self.low + other.low, self.high + other.high)

    def minus(self, other):
        return Bounds(self.low - other.high, self.high - other.low)

    def negate(self):
        return Bounds(-self.high, -self.low)

    def intersect(self, other):
        low, high = max(self.low, other.low), min(self.high, other.high)
        return Bounds(low, high) if low <= high else None

    def record(self):
        return {"min": str(self.low), "max": str(self.high)}


ZERO = Bounds(Fraction(0), Fraction(0))


def exact(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+|/[1-9][0-9]*)?", value):
        eia.unsupported("quantities must be nonnegative exact decimal or fraction strings")
    try:
        return Fraction(value)
    except ValueError:
        eia.unsupported("unsupported exact quantity")


def bounds(value):
    if isinstance(value, list):
        if len(value) != 2:
            eia.unsupported("a quantity range requires two endpoints")
        low, high = map(exact, value)
    else:
        low = high = exact(value)
    if low > high:
        eia.unsupported("quantity range has its endpoints reversed")
    return Bounds(low, high)


def month_number(period):
    day = eia.period_date(period, "monthly")
    return day.year * 12 + day.month - 1


def check_case(case):
    if not isinstance(case, dict) or set(case) != {"schema", "region", "unit", "opening_stock", "months"}:
        eia.unsupported("unexpected or missing stock-flow case fields")
    if (case["schema"] != SCHEMA or case["unit"] != UNIT or not isinstance(case["region"], str)
            or case["region"] not in REGIONS):
        eia.unsupported("expected a regional stock-flow case in thousand barrels")
    if not isinstance(case["months"], list) or not case["months"]:
        eia.unsupported("stock-flow case must include at least one month")
    previous = None
    rows = []
    for month in case["months"]:
        if not isinstance(month, dict) or set(month) != {"period", "closing_stock", *FLOWS}:
            eia.unsupported("each month requires stock and all six physical flows")
        current = month_number(month["period"])
        if previous is not None and current != previous + 1:
            eia.unsupported("months must be unique, consecutive, and in increasing order")
        previous = current
        signed = {name: bounds(month[name]) for name in FLOWS}
        for name in OUT:
            signed[name] = signed[name].negate()
        net = ZERO
        for flow in signed.values():
            net = net.plus(flow)
        rows.append((month["period"], bounds(month["closing_stock"]), signed, net))
    return bounds(case["opening_stock"]), rows


def flows_at_change(signed, net, feasible_delta, delta):
    # Starting from the smallest signed flows, allocate exactly the increase
    # needed for the chosen inventory change. The box has independent inputs.
    residual = delta - net.low
    ranges, witness = {}, {}
    for name, term in signed.items():
        other = Bounds(net.low - term.low, net.high - term.high)
        allowed = term.intersect(feasible_delta.minus(other))
        increase = min(residual, term.high - term.low)
        selected = term.low + increase
        residual -= increase
        ranges[name] = allowed if name in IN else allowed.negate()
        witness[name] = str(selected if name in IN else -selected)
    return ranges, witness


def reconcile(case):
    opening, rows = check_case(case)
    report = {"schema": "forl.crude.stock-flow-result.v1", "region": case["region"],
              "case_digest": ff.b3(ff.canonical(case)), "unit": UNIT,
              "evidence_class": "InferredFromAggregates", "gate_eligible": False}
    stocks = [opening]
    # Forward propagation enforces all earlier observations; backward propagation
    # enforces the later ones. On this path there are no loops or shared flow terms.
    for period, closing, _, net in rows:
        reachable = stocks[-1].plus(net)
        possible = reachable.intersect(closing)
        if possible is None:
            gap = max(closing.low - reachable.high, reachable.low - closing.high)
            return dict(report, status="Infeasible", first_infeasible_month=period,
                        reachable_closing_stock=reachable.record(), declared_closing_stock=closing.record(),
                        minimum_discrepancy=str(gap))
        stocks.append(possible)
    for i in reversed(range(len(rows))):
        stocks[i] = stocks[i].intersect(stocks[i + 1].minus(rows[i][3]))

    results = []
    current = stocks[0].low
    for i, (period, _, signed, net) in enumerate(rows):
        delta = net.intersect(stocks[i + 1].minus(stocks[i]))
        next_stock = max(stocks[i + 1].low, current + net.low)
        flows, witness = flows_at_change(signed, net, delta, next_stock - current)
        year, month = map(int, period.split("-"))
        days = calendar.monthrange(year, month)[1]
        charge = flows["charge"]
        charge_term = signed["charge"]
        other_flows = Bounds(net.low - charge_term.low, net.high - charge_term.high)
        net_supply = other_flows.intersect(delta.minus(charge_term))
        results.append({"period": period, "days": days, "opening_stock": stocks[i].record(),
                        "closing_stock": stocks[i + 1].record(), "stock_change": delta.record(),
                        "net_supply_excluding_charge": net_supply.record(),
                        "flows": {k: v.record() for k, v in flows.items()},
                        "charge_thousand_barrels_per_day": Bounds(charge.low/days, charge.high/days).record(),
                        "feasible_path": {"opening_stock": str(current), "closing_stock": str(next_stock), **witness}})
        current = next_stock
    return dict(report, status="Feasible", months=results)


def share_witness(full_share_case, share):
    months = [dict(m, delivered_imports=str(share * exact(m["delivered_imports"])))
              for m in full_share_case["months"]]
    result = reconcile(dict(full_share_case, months=months))
    if result["status"] != "Feasible":
        raise ArithmeticError("inferred share endpoint violates its stock-flow constraints")
    return {"share": str(share), "physical_case_digest": result["case_digest"],
            "months": [{"period": m["period"], **m["feasible_path"]} for m in result["months"]]}


def infer_common_share(full_share_case):
    """Project the exact stock-and-flow feasibility region onto one constant import share."""
    opening, rows = check_case(full_share_case)
    if any(signed["delivered_imports"].low != signed["delivered_imports"].high for _, _, signed, _ in rows):
        eia.unsupported("share inference requires a resolved full-share delivery volume in every month")
    stocks = [opening] + [closing for _, closing, _, _ in rows]
    lower, upper = Fraction(0), Fraction(1)
    binding = {"min": {"domain": "NonnegativeShare"}, "max": {"domain": "AtMostAllImports"}}
    report = {"schema": "forl.crude.stock-flow-share-result.v1", "region": full_share_case["region"],
              "unit": UNIT, "evidence_class": "InferredFromAggregates", "gate_eligible": False,
              "full_share_physical_case_digest": ff.b3(ff.canonical(full_share_case)),
              "feasible_refinery_share": None, "binding_constraints": binding}
    # For fixed share, forward propagation adds the next net interval and
    # intersects the next stock interval. Each reachable lower bound is the
    # maximum propagated from all earlier stock lower bounds, and each upper
    # bound is the analogous minimum. A nonempty reachable interval continues
    # to intersect the next stock iff each such bound meets its opposite stock
    # bound. This gives the necessary and sufficient contiguous-window tests.
    for end, (period, closing, _, _) in enumerate(rows):
        volume, other = Fraction(0), ZERO
        for start in range(end, -1, -1):
            first, _, signed, net = rows[start]
            imports = signed["delivered_imports"]
            volume += imports.low
            other = other.plus(net.minus(imports))
            required = closing.minus(stocks[start]).minus(other)
            window = {"first_month": first, "last_month": period, "full_share_volume": str(volume),
                      "required_import_volume": required.record()}
            if volume == 0:
                if required.low > 0 or required.high < 0:
                    return dict(report, status="Infeasible", first_infeasible_month=period,
                                reason="NoDeliveriesInConflictingWindow", conflicting_window=window)
                continue
            lo, hi = required.low / volume, required.high / volume
            if lo > lower:
                lower = lo
                binding["min"] = dict(window, required_minimum_share=str(lo))
            if hi < upper:
                upper = hi
                binding["max"] = dict(window, required_maximum_share=str(hi))
            if lower > upper:
                return dict(report, status="Infeasible", first_infeasible_month=period,
                            reason="IncompatibleShareBounds")
    endpoints = [lower] if lower == upper else [lower, upper]
    identification = "PointIdentified" if lower == upper else "PartiallyIdentified"
    if lower == 0 and upper == 1:
        identification = "Unidentified"
    return dict(report, status="Feasible", identification=identification,
                feasible_refinery_share=Bounds(lower, upper).record(),
                endpoint_witnesses=[share_witness(full_share_case, share) for share in endpoints])


def decision_cutoff(source):
    try:
        stamp = ff.epoch(source["as_of"])
    except (ValueError, TypeError):
        eia.unsupported("archive source requires a UTC cutoff")
    if stamp > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="archive cutoff is in the future")
    return stamp


def pinned_capture(source, source_id, ledger, store):
    if not isinstance(source["url"], str):
        eia.unsupported("archive source requires a query URL")
    if not isinstance(source["blake3"], str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", source["blake3"]):
        eia.unsupported("archive source requires the captured payload digest")
    snapshot = eia.as_of(source["url"], source_id, ledger, store, source["as_of"])
    if snapshot["archive"]["blake3"] != source["blake3"]:
        raise ff.Refused(505, "digest_mismatch", 8, detail="selected archive vintage differs from the case digest")
    return snapshot


def delivery_plan(source, resolved):
    """Map each delivery month to contributing customs periods and exact lag weights."""
    raw = source["lag_weights"]
    if not isinstance(raw, list) or not raw:
        eia.unsupported("lag_weights must start at zero months and sum to one")
    weights = [exact(weight) for weight in raw]
    if sum(weights) != 1:
        eia.unsupported("customs-to-delivery lag weights must sum to one")
    plan = []
    for month in resolved["months"]:
        arrival = month_number(month["period"])
        components = []
        for lag, weight in enumerate(weights):
            if weight:
                year, zero_month = divmod(arrival - lag, 12)
                if year < 1:
                    eia.unsupported("lag extends before the first supported calendar month")
                components.append((f"{year:04}-{zero_month + 1:02}", weight))
        plan.append(components)
    return weights, plan


def apply_deliveries(resolved, plan, amounts):
    deliveries = []
    for month, components in zip(resolved["months"], plan):
        parts = []
        amount = Fraction(0)
        for period, weight in components:
            delivered = weight * Fraction(amounts[period])
            parts.append({"customs_period": period, "weight": str(weight), "delivered_volume": str(delivered)})
            amount += delivered
        month["delivered_imports"] = str(amount)
        deliveries.append({"period": month["period"], "modeled_delivered_imports": str(amount), "components": parts})
    return deliveries


def contributing_periods(plan):
    return sorted({period for components in plan for period, _ in components})


def apply_customs(source, resolved, snapshot):
    weights, plan = delivery_plan(source, resolved)
    region = resolved["region"]
    if region == "US":
        eia.unsupported("archived refinery-destination imports currently require PADD 1 through PADD 5")
    destination = {"destinationType": "RP", "destinationId": "RP_" + region[-1]}
    _, params, _ = eia.query(source["url"], "SRC:EIA-09")
    eia.imports.validate_query(params)
    buckets = {}
    for row in snapshot["rows"]:
        buckets.setdefault(row["period"], []).append(row)
    customs = {}
    for period in contributing_periods(plan):
        if period >= snapshot["archive"]["utc"][:7]:
            raise ff.Refused(510, "lookahead_violation", 3, period=period,
                             detail="monthly customs volume was captured before the month was complete")
        mix = eia.imports.monthly_mix(buckets.get(period, []), period, destination)
        customs[period] = mix["total_reported_quantity"]
    return {"source_id": "SRC:EIA-09", "destination": destination, "archive": snapshot["archive"],
            "as_of": source["as_of"], "customs_quantity_unit": UNIT, "observed_customs_receipts": customs,
            "declared_lag_weights": [str(w) for w in weights], "modeled_deliveries": apply_deliveries(resolved, plan, customs)}


def apply_company_imports(source, resolved, ledger, store):
    """Use processing-PADD published crude imports and keep the independently reported company coverage."""
    region = resolved["region"]
    if region == "US":
        eia.unsupported("company_import_source requires a single PADD processing district")
    infer = source["refinery_share"] == "infer"
    share = Fraction(1) if infer else exact(source["refinery_share"])
    if share > 1:
        eia.unsupported("refinery_share must be an exact fraction in [0, 1]")
    weights, plan = delivery_plan(source, resolved)
    periods = contributing_periods(plan)
    pins = source["company_digests"]
    if not isinstance(pins, dict) or set(pins) != set(periods):
        eia.unsupported("pin exactly one company file for each contributing customs month, including carry-in")
    if any(not isinstance(v, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", v)
           for v in (source["aggregate_digest"], *pins.values())):
        eia.unsupported("company and aggregate sources require BLAKE3 payload digests")

    # Workbook analysis is optional for cases using declared volumes or the API archive.
    try:
        import eia_import_coverage as coverage
    except ImportError as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail=f"company import workbook reader unavailable: {exc}") from exc
    months, refinery_receipts = {}, {}
    for period in periods:
        report = coverage.coverage(ledger, store, source["as_of"], period, "processing")
        comparison = report["comparisons"]["processing"]
        aggregate = comparison["aggregate_archive"]
        company = report["company_archive"]
        if company["blake3"] != pins[period] or aggregate["blake3"] != source["aggregate_digest"]:
            raise ff.Refused(505, "digest_mismatch", 8, period=period,
                             detail="company or processing aggregate vintage differs from the case pin")
        control = comparison["regions"][region]
        if control["published_quantity"] is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, region=region,
                             detail="processing district has no published crude import volume")
        refinery_receipts[period] = str(share * control["published_quantity"])
        months[period] = {"company_archive": company, "aggregate_archive": aggregate,
                          "regional_coverage": control, "company_unassigned_padd": comparison["company_unassigned_padd"],
                          "company_outside_five_padds": comparison["company_outside_five_padds"],
                          "company_unknown_processor_crude_all_regions": report["company_unknown_processor_crude"]}
    evidence = {"source_ids": ["SRC:EIA-08", "SRC:EIA-04"], "basis": "processing", "region": region,
                "as_of": source["as_of"], "customs_quantity_unit": UNIT, "coverage_allocation": "Unallocated",
                "observed_controls": months, "declared_lag_weights": [str(w) for w in weights]}
    deliveries = apply_deliveries(resolved, plan, refinery_receipts)
    if infer:
        return dict(evidence, share_model="CommonAcrossWindow", full_share_deliveries=deliveries)
    return dict(evidence, declared_refinery_share=str(share), assumed_refinery_receipts=refinery_receipts,
                modeled_deliveries=deliveries)


def refinery_observations(source, resolved, snapshot, table, series, process):
    parsed, _, _ = eia.query(source["url"], "SRC:EIA-04")
    routes = {"stoc/typ", "stoc/ref"} if table == "stoc/typ" else {table}
    if parsed.path.rstrip("/") not in {f"/v2/petroleum/{route}/data" for route in routes}:
        eia.unsupported(f"{series} requires the PSM {table} table")
    area = "NUS" if resolved["region"] == "US" else "R" + resolved["region"][-1] + "0"
    observations = {}
    for row in snapshot["rows"]:
        if row["series"] != series:
            continue
        dims = row["dimensions"]
        if (dims.get("duoarea"), dims.get("product"), dims.get("process")) != (area, "EPC0", process):
            eia.unsupported(f"{series} has inconsistent area, product or process")
        if row["unit"] not in {"MBBL", "thousand barrels"}:
            eia.unsupported(f"{series} requires volume in thousand barrels")
        if row["period"] in observations:
            eia.unsupported(f"multiple observations for one period in {series}")
        observations[row["period"]] = row["value"]
    return observations


def observed_volume(observations, period, snapshot, series):
    if period >= snapshot["archive"]["utc"][:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=period,
                         detail="monthly data captured before the month was complete")
    value = observations.get(period)
    if value is None:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, series=series,
                         detail="required monthly volume is missing or suppressed")
    return str(exact(value))


def apply_charge(source, resolved, snapshot):
    """Constrain charge to the refinery-only PSM crude input volume for the region."""
    area = "NUS" if resolved["region"] == "US" else "R" + resolved["region"][-1] + "0"
    series = "MCRRO_" + area + "_1"
    observations = refinery_observations(source, resolved, snapshot, "pnp/inpt2", series, "YIY")
    observed = {}
    for month in resolved["months"]:
        period = month["period"]
        observed[period] = month["charge"] = observed_volume(observations, period, snapshot, series)
    return {"source_id": "SRC:EIA-04", "archive": snapshot["archive"], "as_of": source["as_of"],
            "series": series, "unit": UNIT, "observation_kind": "MonthlyRefineryNetInputOfCrudeOil",
            "observed_charge": observed}


def apply_refinery_stocks(source, resolved, snapshot):
    """Previous month-end stock opens the first month; each current month-end closes it."""
    region = resolved["region"]
    series = "MCRRS" + ("US1" if region == "US" else "P" + region[-1] + "1")
    observations = refinery_observations(source, resolved, snapshot, "stoc/typ", series, "SKR")
    year, zero_month = divmod(month_number(resolved["months"][0]["period"]) - 1, 12)
    if year < 1:
        eia.unsupported("first balance month requires a supported preceding month-end")
    preceding = f"{year:04}-{zero_month + 1:02}"
    resolved["opening_stock"] = observed_volume(observations, preceding, snapshot, series)
    observed = {preceding: resolved["opening_stock"]}
    for month in resolved["months"]:
        period = month["period"]
        observed[period] = month["closing_stock"] = observed_volume(observations, period, snapshot, series)
    return {"source_id": "SRC:EIA-04", "archive": snapshot["archive"], "as_of": source["as_of"],
            "series": series, "unit": UNIT, "observation_kind": "MonthEndCrudeStocksAtRefineries",
            "opening_observation_period": preceding, "observed_month_end_stocks": observed}


def archived_case(case, ledger, store):
    """Resolve the monthly observations against captures visible at a common cutoff."""
    if not ledger or not store:
        eia.unsupported("archive-backed cases require --ledger and --store")
    if not isinstance(case.get("months"), list) or not case["months"]:
        eia.unsupported("archive-backed case must include months")
    if "customs_source" in case and "company_import_source" in case:
        eia.unsupported("delivered imports must use a single customs source")
    adapters = {"company_import_source": ("delivered_imports", "from_company_coverage", None, apply_company_imports),
                "stock_source": ("closing_stock", "from_refinery_stocks", "SRC:EIA-04", apply_refinery_stocks),
                "customs_source": ("delivered_imports", "from_customs", "SRC:EIA-09", apply_customs),
                "charge_source": ("charge", "from_psm", "SRC:EIA-04", apply_charge)}
    resolved = {k: v for k, v in case.items() if k not in adapters}
    if any(not isinstance(month, dict) for month in case["months"]):
        eia.unsupported("expected objects for the stock-flow case months")
    resolved["months"] = [dict(month) for month in case["months"]]
    active = {key: adapter for key, adapter in adapters.items() if key in case}
    if not active:
        eia.unsupported("case has no archived sources")
    for key, (field, marker, _, _) in active.items():
        expected = {"url", "as_of", "blake3"}
        if key == "company_import_source":
            expected = {"as_of", "company_digests", "aggregate_digest", "lag_weights", "refinery_share"}
        elif key == "customs_source":
            expected.add("lag_weights")
        if not isinstance(case[key], dict) or set(case[key]) != expected:
            eia.unsupported(f"{key} requires {', '.join(sorted(expected))}")
        for month in resolved["months"]:
            if month.get(field) != marker:
                eia.unsupported(f"{key} requires {field} set to {marker} in each month")
            month[field] = "0"
    if "stock_source" in active:
        if resolved.get("opening_stock") != "from_refinery_stocks":
            eia.unsupported("stock_source requires opening_stock set to from_refinery_stocks")
        resolved["opening_stock"] = "0"
    check_case(resolved)
    if len({decision_cutoff(case[key]) for key in active}) != 1:
        eia.unsupported("all archived sources in one balance must share a decision cutoff")
    evidence = {}
    for key, (_, _, source_id, apply) in active.items():
        source = case[key]
        if key == "company_import_source":
            evidence[key] = apply(source, resolved, ledger, store)
        else:
            snapshot = pinned_capture(source, source_id, ledger, store)
            evidence[key] = apply(source, resolved, snapshot)
    if case.get("company_import_source", {}).get("refinery_share") == "infer":
        result = infer_common_share(resolved)
    else:
        result = reconcile(resolved)
        result["physical_case_digest"] = result["case_digest"]
    result["case_digest"] = ff.b3(ff.canonical(case))
    result.update(evidence)
    return result


def read_case(path):
    try:
        with open(path, encoding="utf-8") as stream:
            return json.load(stream, object_pairs_hook=eia.unique_object)
    except (OSError, UnicodeError, ValueError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=str(exc)) from exc


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", required=True)
    parser.add_argument("--ledger", help="ledger containing EIA capture receipts")
    parser.add_argument("--store", help="content-addressed EIA payload store")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        case = read_case(args.case)
        if isinstance(case, dict) and {"customs_source", "company_import_source", "charge_source", "stock_source"}.intersection(case):
            result = archived_case(case, args.ledger, args.store)
        else:
            if args.ledger or args.store:
                eia.unsupported("archive arguments require a stock, charge or import source")
            result = reconcile(case)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0 if result["status"] == "Feasible" else 3
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
