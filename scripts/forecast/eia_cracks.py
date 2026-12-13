#!/usr/bin/env python3
"""Internal 3-2-1 spot cracks from one complete, verified EIA-15 archive snapshot.

Select three explicit series in the same retained query. All components must
have the same observation date; missing quotes remain gaps. --as-of selects
capture availability, not a guessed publisher release time. Analyze permission
is checked at the actual read time by eia_vintages.as_of.
"""
import argparse
from decimal import Decimal
from fractions import Fraction
import json
import math
import sys

import eia_market_rights as market
import eia_vintages as eia
import forl_forecast as ff

SOURCE = "SRC:EIA-15"
ROLES = ("crude", "gasoline", "distillate")
UNITS = {"crude": {"Dollars per Barrel", "$/BBL"},
         "gasoline": {"Dollars per Gallon", "$/GAL"},
         "distillate": {"Dollars per Gallon", "$/GAL"}}
OUTPUT_UNIT = "USD/bbl of crude input"
FORMULA = "(2 * 42 * gasoline + 42 * distillate - 3 * crude) / 3"


def unsupported(detail, **context):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail, **context)


def select_series(crude, gasoline, distillate):
    selected = dict(zip(ROLES, (crude, gasoline, distillate)))
    if any(not market.identifier(value) or value.strip() != value for value in selected.values()):
        unsupported("supply one exact, nonempty series identifier for each crack component")
    if len(set(selected.values())) != len(ROLES):
        unsupported("crude, gasoline and distillate must select three distinct series")
    return selected


def component_rows(rows, selected):
    """Resolve each explicit series to one stable full quote identity."""
    role_by_series = {series: role for role, series in selected.items()}
    indexed = {role: {} for role in ROLES}
    identities = {}
    for row in rows:
        role = role_by_series.get(row["series"])
        if role is None:
            continue
        identity = row["dimensions"]
        if role in identities and identity != identities[role]:
            unsupported("selected series has ambiguous or changing quote dimensions",
                        role=role, series=row["series"])
        identities[role] = identity
        if row["unit"] not in UNITS[role]:
            unsupported("unsupported crack component unit; crude requires USD/bbl and products USD/gal",
                        role=role, series=row["series"], unit=row["unit"])
        if row["frequency"] != "daily" or row["observation_kind"] != "DailySpotPrice":
            unsupported("crack components must be daily EIA spot observations", role=role)
        if row["period"] in indexed[role]:
            unsupported("selected series has more than one quote for an observation date",
                        role=role, series=row["series"], period=row["period"])
        indexed[role][row["period"]] = row
    absent = [{"role": role, "series": selected[role]} for role in ROLES if not indexed[role]]
    if absent:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="selected crack series absent from the complete archived query", missing_series=absent)
    return indexed, identities


def history(url, ledger, store, cutoff, crude_series, gasoline_series, distillate_series, *,
            principal=None, purpose=None, territory=None, visibility="Internal"):
    """Return the daily crack series at one data cutoff, with exact input provenance.

    This is a snapshot of price periods, not a revision history across captures.
    One query supplies all three legs, so no mixed-capture joins are possible.
    """
    selected = select_series(crude_series, gasoline_series, distillate_series)
    snapshot = eia.as_of(url, SOURCE, ledger, store, cutoff, principal=principal, purpose=purpose,
                         territory=territory, visibility=visibility)
    indexed, identities = component_rows(snapshot["rows"], selected)
    dates = sorted(set().union(*(set(by_date) for by_date in indexed.values())))
    capture = {key: snapshot["archive"][key] for key in ("blake3", "bytes", "utc")}
    rows = []
    missing_counts = dict.fromkeys(ROLES, 0)
    for period in dates:
        components = {role: indexed[role].get(period) for role in ROLES}
        missing = []
        for role, component in components.items():
            if component is None or component["value"] is None:
                missing.append({"role": role, "reason": ("ObservationAbsent" if component is None
                                                         else "PublisherValueMissing")})
                missing_counts[role] += 1
        value = None
        if not missing:
            prices = {role: Fraction(Decimal(component["value"])) for role, component in components.items()}
            value = (2 * 42 * prices["gasoline"] + 42 * prices["distillate"] - 3 * prices["crude"]) / 3
        rows.append({"period": period, "status": "MissingComponents" if missing else "Computed",
                     "value": None if value is None else str(value), "value_encoding": "ExactRational",
                     "unit": OUTPUT_UNIT, "components": components, "missing_components": missing,
                     "input_capture": capture, "observation_kind": "DerivedCrackIndex"})
    complete = sum(row["status"] == "Computed" for row in rows)
    result = {"schema": "forl.eia.crack-history.v1", "source_id": SOURCE, "query_url": url,
              "as_of": cutoff, "parser": snapshot["parser"], "archive": snapshot["archive"],
              "availability_basis": snapshot["availability_basis"],
              "derivation": {"algorithm": "forl.eia.crack321@1", "formula": FORMULA,
                             "unit": OUTPUT_UNIT, "value_encoding": "ExactRational",
                             "selection_basis": "OperatorSpecifiedSeries",
                             "selection": {role: {"series": selected[role], "dimensions": identities[role]}
                                           for role in ROLES}},
              "date_basis": "UnionOfSelectedObservationDates", "qualification_asserted": False,
              "coverage": {"dates": len(rows), "computed": complete, "gaps": len(rows) - complete,
                           "missing_components_by_role": missing_counts,
                           "source_policy": snapshot["source_policy"]}, "rows": rows}
    return market.label_result(result, SOURCE, snapshot["use_authorization"])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--url", required=True, help="exact retained EIA-15 query containing all three series")
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--as-of", required=True, help="UTC completed-capture cutoff")
    for role in ROLES:
        parser.add_argument("--" + role + "-series", required=True)
    parser.add_argument("--principal", required=True)
    parser.add_argument("--purpose", choices=market.PURPOSES, required=True)
    parser.add_argument("--territory", required=True)
    parser.add_argument("--visibility", choices=("Internal", "Public"), default="Internal")
    for name in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + name, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        result = history(args.url, args.ledger, args.store, args.as_of,
                         args.crude_series, args.gasoline_series, args.distillate_series,
                         principal=args.principal, purpose=args.purpose, territory=args.territory,
                         visibility=args.visibility)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
