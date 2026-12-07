#!/usr/bin/env python3
r"""Report regional crude net supply implied by refinery stocks and charge.

For each calendar month, net supply excluding charge is the refinery net crude
input plus the change in crude held at refineries. The report uses thousand
barrels throughout. The two observations identify a signed balance. They do
not identify domestic receipts, import deliveries, transfers or losses separately.

Example for the US Gulf Coast in January and February 2023 (run from the repo):
  export CHARGE_URL='https://api.eia.gov/v2/petroleum/pnp/inpt2/data/?frequency=monthly&data[0]=value&facets[series][]=MCRRO_R30_1&start=2023-01&end=2023-02'
  export STOCK_URL='https://api.eia.gov/v2/petroleum/stoc/typ/data/?frequency=monthly&data[0]=value&facets[series][]=MCRRSP31&start=2022-12&end=2023-02'
  python scripts/forecast/refinery_balance.py --region 'PADD 3' --start 2023-01 --end 2023-02 \
    --charge-url "$CHARGE_URL" --stock-url "$STOCK_URL" --as-of "$CUTOFF_UTC" \
    --ledger "$LEDGER" --store "$STORE" --cores 1 --mem-gb 1 --wall-min 1

Capture each exact URL first with eia_vintages.py fetch --source-id SRC:EIA-04
and the same ledger/store and budget arguments. For a replay, supply the UTC
decision time as --as-of. Each source must have a completed capture by then.
Stock coverage starts one month before the balance window.
"""
import argparse
from fractions import Fraction
import json
import math
import sys

import crude_stock_flow as stock_flow
import eia_vintages as eia
import forl_forecast as ff


def report(region, start, end, cutoff, charge_url, stock_url, ledger, store):
    if region not in stock_flow.REGIONS:
        eia.unsupported("expected US or PADD 1 through PADD 5")
    first, last = stock_flow.month_number(start), stock_flow.month_number(end)
    if last < first:
        eia.unsupported("end must be on or after start")
    if start == "0001-01":
        eia.unsupported("first balance month requires a supported preceding month-end")
    stock_flow.decision_cutoff({"as_of": cutoff})
    if end >= cutoff[:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=end,
                         detail="balance month is incomplete at the requested cutoff")

    months = []
    for number in range(first, last + 1):
        year, month = divmod(number, 12)
        months.append({"period": f"{year:04}-{month + 1:02}"})
    resolved = {"region": region, "months": months}
    sources = {}
    for name, url, apply in (("stock", stock_url, stock_flow.apply_refinery_stocks),
                             ("charge", charge_url, stock_flow.apply_charge)):
        snapshot = eia.as_of(url, "SRC:EIA-04", ledger, store, cutoff)
        sources[name] = apply({"url": url, "as_of": cutoff}, resolved, snapshot)

    initial = opening = Fraction(resolved["opening_stock"])
    total_charge = Fraction(0)
    for month in months:
        closing = Fraction(month["closing_stock"])
        charge = Fraction(month["charge"])
        change = closing - opening
        month.update(opening_stock=str(opening), stock_change=str(change),
                     net_supply_excluding_charge=str(charge + change))
        total_charge += charge
        opening = closing
    window_change = opening - initial
    return {"schema": "forl.crude.refinery-balance.v1", "region": region, "start": start, "end": end,
            "as_of": cutoff, "unit": stock_flow.UNIT, "evidence_class": "InferredFromAggregates",
            "gate_eligible": False, "component_mix_status": "Unresolved",
            "identity": "net_supply_excluding_charge = charge + closing_stock - opening_stock",
            "sources": sources, "months": months,
            "window": {"opening_stock": str(initial), "closing_stock": str(opening),
                       "stock_change": str(window_change), "charge": str(total_charge),
                       "net_supply_excluding_charge": str(total_charge + window_change)}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--region", required=True, choices=sorted(stock_flow.REGIONS))
    parser.add_argument("--start", required=True, metavar="YYYY-MM", help="first balance month")
    parser.add_argument("--end", required=True, metavar="YYYY-MM", help="last balance month, inclusive")
    parser.add_argument("--charge-url", required=True, help="captured monthly refinery crude input query")
    parser.add_argument("--stock-url", required=True, help="captured monthly refinery crude stocks query")
    parser.add_argument("--as-of", required=True, help="shared UTC observation cutoff")
    parser.add_argument("--ledger", required=True, help="directory containing the EIA capture ledger")
    parser.add_argument("--store", required=True, help="directory containing the archived payloads")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = report(args.region, args.start, args.end, args.as_of, args.charge_url, args.stock_url,
                        args.ledger, args.store)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
