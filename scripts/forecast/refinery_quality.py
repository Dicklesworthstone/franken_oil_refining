#!/usr/bin/env python3
r"""Read monthly PSM crude input quality for the U.S. or a Petroleum Administration for Defense District.

Capture the exact monthly petroleum/pnp/crq query with eia_vintages.py fetch --source-id SRC:EIA-04.
For example, select both quality series for Gulf Coast refineries with

  QUALITY_URL='https://api.eia.gov/v2/petroleum/pnp/crq/data/?frequency=monthly&data[0]=value&facets[duoarea][]=R30&start=2023-01&end=2023-02'
  python scripts/forecast/refinery_quality.py --quality-url "$QUALITY_URL" --region 'PADD 3' \
      --start 2023-01 --end 2023-02 --as-of "$CUTOFF_UTC" --ledger "$LEDGER" --store "$STORE" \
      --cores 1 --mem-gb 1 --wall-min 1

The publisher reports weighted-average API gravity and sulfur for domestic and foreign crude together.
Form EIA-810 permits respondents to report qualities on a receipts or inputs basis. Monthly observations
retain that scope. Changes are differences of the reported qualities, in degrees API and percentage points.

Use --charge-url with a captured petroleum/pnp/inpt2 query for refinery-only crude net input (MBBL)
to compute a charge-weighted equivalent blend. Each month's reported quality is assumed to represent
that month's charge. API gravity is pooled via volume-weighted specific gravity at 60 F. Sulfur is
pooled by estimated crude mass. The output records the charge covered by each property and rounds
the resulting qualities to two decimal places. --split-month YYYY-MM compares adjacent windows on
either side of the specified month, the first month of the second window.
"""
import argparse
import calendar
from fractions import Fraction
import json
import math
import sys

import crude_stock_flow as stock
import eia_vintages as eia
import forl_forecast as ff
from wk0_registrations import decimal_text


SOURCE = "SRC:EIA-04"
PROPERTIES = {
    "api_gravity": ("MCRAP", "YCG", {"D", "DEG", "Degree", "Degrees", "degree", "degrees"}),
    "sulfur_percent": ("MCRS1", "YCS", {"%", "PCT", "Percent", "percent"}),
}


def month_window(start, end, cutoff):
    first, last = stock.month_number(start), stock.month_number(end)
    if first > last:
        eia.unsupported("start must be on or before end")
    stock.decision_cutoff({"as_of": cutoff})
    if end >= cutoff[:7]:
        raise ff.Refused(510, "lookahead_violation", 3, period=end, detail="requested month is incomplete at cutoff")
    return [f"{number // 12:04}-{number % 12 + 1:02}" for number in range(first, last + 1)]


def quality_rows(region, url, snapshot, periods):
    parsed, _, _ = eia.query(url, SOURCE)
    if parsed.path.rstrip("/") != "/v2/petroleum/pnp/crq/data":
        eia.unsupported("crude input qualities require PSM pnp/crq")
    area = "NUS" if region == "US" else f"R{region[-1]}0"
    suffix = "US2" if region == "US" else f"P{region[-1]}2"
    series = {name: prefix + suffix for name, (prefix, _, _) in PROPERTIES.items()}
    by_id = {identity: name for name, identity in series.items()}
    rows = {period: {} for period in periods}
    seen = set()
    for row in snapshot["rows"]:
        name = by_id.get(row["series"])
        if name is None:
            continue
        seen.add(name)
        _, process, units = PROPERTIES[name]
        if row["dimensions"] != {"product": "EPC0", "process": process, "duoarea": area} or row["unit"] not in units:
            eia.unsupported(f"unexpected product, area, process or units for {row['series']}")
        period = row["period"]
        if period not in rows:
            continue
        if period >= snapshot["archive"]["utc"][:7]:
            raise ff.Refused(510, "lookahead_violation", 3, period=period, detail="capture predates month end")
        if name in rows[period]:
            eia.unsupported(f"duplicate quality observation for {period} {name}")
        value = row["value"]
        if value is None:
            status = "Withheld" if row["publisher"]["value"] == "W" else "Unreported"
        else:
            quantity = Fraction(value)
            if ((name == "api_gravity" and quantity <= Fraction("-131.5"))
                    or (name == "sulfur_percent" and not 0 <= quantity <= 100)):
                eia.unsupported(f"out-of-domain {name} for {period}")
            status = "Reported"
        rows[period][name] = (value, status)
    if not seen:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail=f"no crude quality series for {region}")
    months = []
    for period, properties in rows.items():
        row = {"period": period, "status": {}}
        for name in PROPERTIES:
            row[name], row["status"][name] = properties.get(name, (None, "Absent"))
        months.append(row)
    return series, months


def changes(left, right):
    result = {}
    for name, unit in (("api_gravity", "api_degrees"), ("sulfur_percent", "sulfur_percentage_points")):
        a, b = left[name], right[name]
        result[unit] = None if a is None or b is None else decimal_text(Fraction(b) - Fraction(a))
    return result


def charge_window(months):
    """Pool the monthly regional observations using volume, density and sulfur mass."""
    total_charge = gravity_charge = sulfur_charge = mass = sulfur_mass_percent = Fraction(0)
    days = 0
    for month in months:
        year, number = map(int, month["period"].split("-"))
        days += calendar.monthrange(year, number)[1]
        charge = Fraction(month["charge"])
        total_charge += charge
        if month["api_gravity"] is None or not charge:
            continue
        gravity = Fraction(month["api_gravity"])
        # EIA-810 form instructions convert to specific gravity before pooling by volume.
        density = Fraction("141.5") / (Fraction("131.5") + gravity)
        monthly_mass = charge * density
        gravity_charge += charge
        mass += monthly_mass
        if month["sulfur_percent"] is not None:
            sulfur_charge += charge
            sulfur_mass_percent += monthly_mass * Fraction(month["sulfur_percent"])
    api = Fraction("141.5") * total_charge / mass - Fraction("131.5") if mass and gravity_charge == total_charge else None
    sulfur = sulfur_mass_percent / mass if mass and sulfur_charge == total_charge else None
    daily_charge = total_charge / days
    result = {"start": months[0]["period"], "end": months[-1]["period"], "days": days,
              "charge_thousand_barrels": str(total_charge), "mean_daily_charge_thousand_barrels": str(daily_charge),
              "charge_covered_thousand_barrels": {"api_gravity": str(gravity_charge), "sulfur_percent": str(sulfur_charge)},
              "api_gravity": display_quality(api), "sulfur_percent": display_quality(sulfur)}
    return result, (api, sulfur, daily_charge)


def display_quality(value):
    """Round to the two-decimal reporting precision, using the exact rational value."""
    if value is None:
        return None
    hundredths = round(value * 100)
    sign = "-" if hundredths < 0 else ""
    return f"{sign}{abs(hundredths) // 100}.{abs(hundredths) % 100:02}"


def charge_summary(region, periods, cutoff, charge_url, ledger, store, months, split_month):
    snapshot = eia.as_of(charge_url, SOURCE, ledger, store, cutoff)
    charge_source = stock.apply_charge({"url": charge_url, "as_of": cutoff},
                                       {"region": region, "months": months}, snapshot)
    window, _ = charge_window(months)
    result = {"charge_source": charge_source, "equivalent_blend": window,
              "blend_basis": "MonthlyReportedQualitiesAppliedToRefineryCharge",
              "blend_evidence_class": "InferredFromAggregates", "quality_decimals": 2}
    if split_month:
        split = periods.index(split_month)
        before, before_values = charge_window(months[:split])
        after, after_values = charge_window(months[split:])
        deltas = [b - a if a is not None and b is not None else None for a, b in zip(before_values, after_values)]
        result["comparison"] = {"before": before, "after": after,
                                "change": {"api_degrees": display_quality(deltas[0]),
                                           "sulfur_percentage_points": display_quality(deltas[1]),
                                           "mean_daily_charge_thousand_barrels": str(deltas[2])}}
    return result


def report(region, start, end, cutoff, quality_url, ledger, store, charge_url=None, split_month=None):
    if region not in stock.REGIONS:
        eia.unsupported("expected US or PADD 1 through PADD 5")
    periods = month_window(start, end, cutoff)
    if split_month is not None and (not charge_url or split_month not in periods[1:]):
        eia.unsupported("split-month requires a charge query and at least one complete month on each side")
    snapshot = eia.as_of(quality_url, SOURCE, ledger, store, cutoff)
    series, months = quality_rows(region, quality_url, snapshot, periods)
    for earlier, later in zip(months, months[1:]):
        later["change_from_preceding_month"] = changes(earlier, later)
    result = {"schema": "forl.crude.refinery-quality.v1", "region": region, "start": start, "end": end,
            "as_of": cutoff, "basis": "EIA810DomesticAndForeignCrudeReceiptsOrInputs",
            "units": {"api_gravity": "degrees API at 60 F", "sulfur_percent": "percent by weight"},
            "quality_source": {"source_id": SOURCE, "archive": snapshot["archive"], "series": series},
            "months": months, "change_first_to_last": changes(months[0], months[-1]),
            "paired_months": sum(all(m[name] is not None for name in PROPERTIES) for m in months),
            "gate_eligible": False}
    if charge_url:
        result.update(charge_summary(region, periods, cutoff, charge_url, ledger, store, months, split_month))
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--region", required=True, choices=sorted(stock.REGIONS))
    for flag in ("quality-url", "start", "end", "as-of", "ledger", "store"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--charge-url", help="captured PSM refinery crude input query")
    parser.add_argument("--split-month", help="first month of the second charge-weighted window")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = report(args.region, args.start, args.end, args.as_of, args.quality_url, args.ledger, args.store,
                        args.charge_url, args.split_month)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
