#!/usr/bin/env python3
"""Reconcile monthly regional crude inventories, receipts, transfers, charge and losses.

Run: python scripts/forecast/crude_stock_flow.py --case CASE.json --cores 1 --mem-gb 1 --wall-min 1

A case declares region ("US" or "PADD 1" through "PADD 5"), unit ("thousand barrels"),
opening_stock and contiguous months. Each month declares period, closing_stock,
delivered_imports, domestic_receipts, transfers_in, transfers_out, charge and losses.
Quantities are nonnegative exact strings ("2.5" or "5/2") or inclusive [low, high]
pairs of strings. Every flow is a monthly volume at the same regional boundary.
See tests/fixtures/crude_stock_flow/turnaround.json for a complete case.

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
        results.append({"period": period, "days": days, "opening_stock": stocks[i].record(),
                        "closing_stock": stocks[i + 1].record(), "stock_change": delta.record(),
                        "flows": {k: v.record() for k, v in flows.items()},
                        "charge_thousand_barrels_per_day": Bounds(charge.low/days, charge.high/days).record(),
                        "feasible_path": {"opening_stock": str(current), "closing_stock": str(next_stock), **witness}})
        current = next_stock
    return dict(report, status="Feasible", months=results)


def read_case(path):
    try:
        with open(path, encoding="utf-8") as stream:
            return json.load(stream, object_pairs_hook=eia.unique_object)
    except (OSError, UnicodeError, ValueError) as exc:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=str(exc)) from exc


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", required=True)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = reconcile(read_case(args.case))
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0 if result["status"] == "Feasible" else 3
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
