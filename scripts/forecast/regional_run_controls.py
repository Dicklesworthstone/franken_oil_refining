"""Resolve regional charge and refinery-stock controls from retained PSM workbooks."""
import re

import crude_stock_flow as stock
import eia_refinery_controls as controls
import eia_vintages as eia
import forl_forecast as ff


def resolve(case, ledger, store):
    if not ledger or not store:
        eia.unsupported("regional_control_source requires --ledger and --store")
    source = case["regional_control_source"]
    if (not isinstance(source, dict) or set(source) not in (
            {"as_of", "charge_digest"}, {"as_of", "stock_digest"}, {"as_of", "charge_digest", "stock_digest"})):
        eia.unsupported("regional_control_source requires as_of and explicit charge or stock workbook digests")
    if any(not isinstance(v, str) or not re.fullmatch(r"blake3:[0-9a-f]{64}", v)
           for k, v in source.items() if k != "as_of"):
        eia.unsupported("each regional source requires a BLAKE3 workbook digest")
    stock.decision_cutoff(source)
    resolved = {k: v for k, v in case.items() if k != "regional_control_source"}
    window = case.get("schema") == "forl.regional-run-window.v1"
    if window:
        months = case.get("months")
        if not isinstance(months, list) or not months or any(not isinstance(m, dict) for m in months):
            eia.unsupported("regional archive controls require consecutive reporting months")
        rows = resolved["months"] = [dict(m) for m in months]
    elif case.get("schema") == "forl.regional-run-month.v1":
        rows = [resolved]
    else:
        eia.unsupported("regional archive controls require a run month or run window case")
    periods = [row.get("period") for row in rows]
    sequence = [stock.month_number(p) for p in periods]
    if any(b != a + 1 for a, b in zip(sequence, sequence[1:])):
        eia.unsupported("archived run months must be consecutive and ordered")
    region, cutoff = case.get("region"), source["as_of"]
    if not isinstance(region, str) or region not in stock.REGIONS:
        eia.unsupported("archive controls require a US or PADD region")
    evidence = {"as_of": cutoff, "availability_basis": "FirstFetch"}
    def observe(metric, start, digest):
        series = controls.select(ledger, store, cutoff, region, start, periods[-1], metric, digest=digest)
        evidence[metric] = {"series": series["series"], "unit": series["unit"], "archive": series["archive"]}
        return series["months"]
    def value(table, period, metric):
        entry = table.get(period)
        if not entry or entry["status"] != "Reported" or entry["value"] is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, metric=metric,
                             detail="a required observed regional volume is missing or withheld")
        return str(stock.exact(entry["value"]))
    if "charge_digest" in source:
        if any(row.get("regional_charge") != "from_psm" for row in rows):
            eia.unsupported("all regional_charge values must be from_psm for a charge workbook")
        table = observe("charge", periods[0], source["charge_digest"])
        for row in rows:
            row["regional_charge"] = value(table, row["period"], "charge")
    if "stock_digest" in source:
        if not window or resolved.get("regional_stocks") != "from_psm":
            eia.unsupported("the stock workbook requires a run window with regional_stocks set to from_psm")
        year, zero_month = divmod(sequence[0] - 1, 12)
        if year < 1:
            eia.unsupported("the window needs a supported preceding month-end for opening stock")
        previous = f"{year:04}-{zero_month + 1:02}"
        table = observe("stocks", previous, source["stock_digest"])
        resolved["regional_stocks"] = {"opening": value(table, previous, "stocks"),
                                       "closings": [value(table, p, "stocks") for p in periods]}
    return resolved, evidence
