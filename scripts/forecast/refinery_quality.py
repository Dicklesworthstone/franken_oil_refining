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

Use --charge-url and --slate-case FILE to compare an assumed charged slate with all three reported
observations. The case declares both the modeled region and its monthly components, for example

  {"schema":"forl.crude.charged-slate.v1","region":"PADD 3","unit":"thousand barrels",
   "tolerances":{"charge_thousand_barrels":"1","api_degrees":"0.01","sulfur_percentage_points":"0.01"},
   "months":[{"period":"2023-01","components":[
     {"id":"A","charge":"200000","api_gravity":"34","sulfur_percent":"1.1"},
     {"id":"B","charge":"52976","api_gravity":"35","sulfur_percent":"1.4"}]}]}

Include each month in the reporting window exactly once. Quantities and tolerances are exact
strings. Residuals use predicted minus reported. Quality checks are conditional on correspondence
between EIA-810's reported basis and refinery charge.

The same --slate-case option also accepts a two-endmember inverse problem, for example

  {"schema":"forl.crude.two-endmember.v1","region":"PADD 3","first_share_bounds":["0","1"],
   "tolerances":{"api_degrees":"0.01","sulfur_percentage_points":"0.01"},
   "endmembers":[{"id":"A","api_gravity":"10","sulfur_percent":"2"},
                 {"id":"B","api_gravity":"45.375","sulfur_percent":"0.2"}]}

The inferred monthly shares apply to refinery charge under a constant two-component assay assumption.
The assay-specific mass and volume equations yield exact limits for each reported property and their
intersection. A missing property contributes no inequality. At zero charge, shares are undefined.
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


def pooled_quality(components):
    """Pool volume, density and sulfur mass using exact rational quantities."""
    total_charge = gravity_charge = sulfur_charge = mass = sulfur_mass_percent = Fraction(0)
    for component in components:
        charge = Fraction(component["charge"])
        total_charge += charge
        if component["api_gravity"] is None or not charge:
            continue
        gravity = Fraction(component["api_gravity"])
        # EIA-810 converts API gravity to specific gravity before pooling by volume.
        component_mass = charge * Fraction("141.5") / (Fraction("131.5") + gravity)
        gravity_charge += charge
        mass += component_mass
        if component["sulfur_percent"] is not None:
            sulfur_charge += charge
            sulfur_mass_percent += component_mass * Fraction(component["sulfur_percent"])
    api = None
    if mass and gravity_charge == total_charge:
        api = Fraction("141.5") * total_charge / mass - Fraction("131.5")
    sulfur = sulfur_mass_percent / mass if mass and sulfur_charge == total_charge else None
    return total_charge, api, sulfur, {"api_gravity": str(gravity_charge), "sulfur_percent": str(sulfur_charge)}


def charge_window(months):
    total_charge, api, sulfur, covered = pooled_quality(months)
    days = sum(calendar.monthrange(*map(int, m["period"].split("-")))[1] for m in months)
    daily_charge = total_charge / days
    result = {"start": months[0]["period"], "end": months[-1]["period"], "days": days,
              "charge_thousand_barrels": str(total_charge), "mean_daily_charge_thousand_barrels": str(daily_charge),
              "charge_covered_thousand_barrels": covered,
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


SLATE_CHECKS = {"charge": "charge_thousand_barrels", "api_gravity": "api_degrees",
                "sulfur_percent": "sulfur_percentage_points"}


def declared_assay(row):
    gravity = row["api_gravity"]
    if isinstance(gravity, str) and gravity.startswith("-"):
        gravity = -stock.exact(gravity[1:])
    else:
        gravity = stock.exact(gravity)
    sulfur = stock.exact(row["sulfur_percent"])
    if gravity <= Fraction("-131.5") or sulfur > 100:
        eia.unsupported("declared component has physically invalid gravity or sulfur content")
    return gravity, sulfur


def declared_components(month):
    if not isinstance(month, dict) or set(month) != {"period", "components"} or not isinstance(month["components"], list):
        eia.unsupported("each charged slate month needs a period and a component list")
    components, ids = [], set()
    for row in month["components"]:
        if not isinstance(row, dict) or set(row) != {"id", *SLATE_CHECKS}:
            eia.unsupported("each component needs id, charge, api_gravity and sulfur_percent")
        identity = row["id"]
        if not isinstance(identity, str) or not identity.strip() or identity in ids:
            eia.unsupported("component identifiers must be distinct nonempty strings within a month")
        ids.add(identity)
        gravity, sulfur = declared_assay(row)
        components.append({"charge": stock.exact(row["charge"]), "api_gravity": gravity, "sulfur_percent": sulfur})
    return components


def check_slate(case, region, observations):
    if not isinstance(case, dict) or set(case) != {"schema", "region", "unit", "tolerances", "months"}:
        eia.unsupported("expected a regional charged-slate case with units, tolerances and months")
    if case["schema"] != "forl.crude.charged-slate.v1" or case["region"] != region or case["unit"] != stock.UNIT:
        eia.unsupported("charged-slate schema, region or volume units differ from the report")
    if not isinstance(case["tolerances"], dict) or set(case["tolerances"]) != set(SLATE_CHECKS.values()):
        eia.unsupported("declare an absolute tolerance for charge, API gravity and sulfur percentage points")
    tolerances = {key: stock.exact(value) for key, value in case["tolerances"].items()}
    if not isinstance(case["months"], list) or len(case["months"]) != len(observations):
        eia.unsupported("charged-slate case must cover every reporting month")
    months = []
    for candidate, observed in zip(case["months"], observations):
        components = declared_components(candidate)
        if candidate["period"] != observed["period"]:
            eia.unsupported("charged-slate periods must match the reporting window in calendar order")
        volume, api, sulfur, _ = pooled_quality(components)
        checks = {}
        modeled_values = {"charge": volume, "api_gravity": api, "sulfur_percent": sulfur}
        for name, unit in SLATE_CHECKS.items():
            modeled, actual = modeled_values[name], observed[name]
            # A zero-charge month has no charged blend even if quality on a receipts basis was reported.
            comparable = modeled is not None and actual is not None and (name == "charge" or Fraction(observed["charge"]) > 0)
            residual = modeled - Fraction(actual) if comparable else None
            outside = abs(residual) - tolerances[unit] if comparable else None
            status = "Unavailable" if outside is None else ("OutsideTolerance" if outside > 0 else "WithinTolerance")
            checks[name] = {"status": status, "modeled": str(modeled) if modeled is not None else None,
                            "reported": actual, "residual": str(residual) if comparable else None,
                            "excess_over_tolerance": str(max(0, outside)) if comparable else None}
        months.append({"period": candidate["period"], "component_count": len(components), "checks": checks})
    outside = [m["period"] for m in months if any(c["status"] == "OutsideTolerance" for c in m["checks"].values())]
    incomplete = [m["period"] for m in months if any(c["status"] == "Unavailable" for c in m["checks"].values())]
    return {"case_digest": ff.b3(ff.canonical(case)), "tolerances": case["tolerances"],
            "evidence_class": "DeclaredAssumptions", "quality_comparison_basis": "AssumeReportedQualityRepresentsCharge",
            "outside_tolerance_months": outside, "incompletely_compared_months": incomplete, "months": months}


def share_constraint(bounds, intercept, at_one):
    """Intersect with the half-line (1-x)*intercept + x*at_one >= 0."""
    slope = at_one - intercept
    if not slope:
        return bounds if intercept >= 0 else None
    boundary = -intercept / slope
    low = max(bounds.low, boundary) if slope > 0 else bounds.low
    high = min(bounds.high, boundary) if slope < 0 else bounds.high
    return stock.Bounds(low, high) if low <= high else None


def solve_share(observed, tolerances, assays, prior):
    # For a candidate share, SG and sulfur mass per volume interpolate linearly.
    # Multiplying the observed ratio bounds by positive mixed SG preserves order.
    by_property = {}
    joint = prior
    for name, key in (("api_gravity", "api_degrees"), ("sulfur_percent", "sulfur_percentage_points")):
        if observed[name] is None:
            continue
        value = Fraction(observed[name])
        low, high = value - tolerances[key], value + tolerances[key]
        if name == "api_gravity":
            ends = [(Fraction("141.5") - (low + Fraction("131.5")) * sg,
                     (high + Fraction("131.5")) * sg - Fraction("141.5")) for sg, _ in assays]
        else:
            ends = [(sg * (sulfur - low), sg * (high - sulfur)) for sg, sulfur in assays]
        allowed = prior
        # x is the share of the first endmember; x=0 gives the second endmember's property.
        for at_one, at_zero in zip(ends[0], ends[1]):
            allowed = share_constraint(allowed, at_zero, at_one)
            if allowed is None:
                break
        by_property[name] = allowed.record() if allowed is not None else None
        joint = joint.intersect(allowed) if joint is not None and allowed is not None else None
    return joint, by_property


def infer_endmembers(case, region, months):
    if set(case) != {"schema", "region", "first_share_bounds", "tolerances", "endmembers"} or case["region"] != region:
        eia.unsupported("two-endmember case must specify the matching region, share bounds, tolerances and assays")
    if not isinstance(case["tolerances"], dict) or set(case["tolerances"]) != {"api_degrees", "sulfur_percentage_points"}:
        eia.unsupported("two-endmember case requires absolute API and sulfur tolerances")
    tolerances = {k: stock.exact(v) for k, v in case["tolerances"].items()}
    prior = stock.bounds(case["first_share_bounds"])
    if prior.high > 1:
        eia.unsupported("component volume shares must be between zero and one")
    if not isinstance(case["endmembers"], list) or len(case["endmembers"]) != 2:
        eia.unsupported("exactly two endmembers are required")
    names, assays = [], []
    for member in case["endmembers"]:
        if not isinstance(member, dict) or set(member) != {"id", "api_gravity", "sulfur_percent"}:
            eia.unsupported("an endmember requires id, api_gravity and sulfur_percent")
        label = member["id"]
        if not isinstance(label, str) or not label.strip() or label in names:
            eia.unsupported("two distinct nonempty endmember identifiers are required")
        api, sulfur = declared_assay(member)
        names.append(label)
        assays.append((Fraction("141.5") / (Fraction("131.5") + api), sulfur))
    results = []
    for observed in months:
        volume = Fraction(observed["charge"])
        result = {"period": observed["period"], "charge_thousand_barrels": str(volume)}
        if not volume:
            result.update(status="ZeroCharge", first_share=None, first_share_by_property={},
                          component_charge_thousand_barrels={label: {"min": "0", "max": "0"} for label in names})
        else:
            joint, by_property = solve_share(observed, tolerances, assays, prior)
            result["first_share_by_property"] = by_property
            if joint is None:
                result.update(status="IncompatibleUnderDeclaredBasis", first_share=None, component_charge_thousand_barrels=None)
            else:
                status = {0: "NoQualityObservation", 1: "FeasibleWithOneProperty", 2: "FeasibleWithBothProperties"}
                result.update(status=status[len(by_property)], first_share=joint.record(), component_charge_thousand_barrels={
                    names[0]: stock.Bounds(volume * joint.low, volume * joint.high).record(),
                    names[1]: stock.Bounds(volume * (1 - joint.high), volume * (1 - joint.low)).record()})
        results.append(result)
    return {"case_digest": ff.b3(ff.canonical(case)), "evidence_class": "InferredFromAggregates",
            "quality_comparison_basis": "AssumeReportedQualityRepresentsCharge", "endmember_ids": names,
            "declared_first_share_bounds": prior.record(), "tolerances": case["tolerances"], "months": results}


def report(region, start, end, cutoff, quality_url, ledger, store, charge_url=None, split_month=None, slate_case=None):
    if region not in stock.REGIONS:
        eia.unsupported("expected US or PADD 1 through PADD 5")
    if slate_case is not None and not charge_url:
        eia.unsupported("charged-slate checks require archived refinery-only charge")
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
    if slate_case is not None:
        if isinstance(slate_case, dict) and slate_case.get("schema") == "forl.crude.two-endmember.v1":
            result["endmember_inference"] = infer_endmembers(slate_case, region, months)
        else:
            result["slate_check"] = check_slate(slate_case, region, months)
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--region", required=True, choices=sorted(stock.REGIONS))
    for flag in ("quality-url", "start", "end", "as-of", "ledger", "store"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--charge-url", help="captured PSM refinery crude input query")
    parser.add_argument("--split-month", help="first month of the second charge-weighted window")
    parser.add_argument("--slate-case", help="declared monthly regional charged slate, as JSON")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(v is None or not math.isfinite(v) or v <= 0 for v in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        case = stock.read_case(args.slate_case) if args.slate_case else None
        if args.slate_case and not isinstance(case, dict):
            eia.unsupported("charged-slate case must be a JSON object")
        result = report(args.region, args.start, args.end, args.as_of, args.quality_url, args.ledger, args.store,
                        args.charge_url, args.split_month, case)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
