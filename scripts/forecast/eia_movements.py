"""Interpret the EIA-13 monthly inter-PADD movements tables.

EIA's duoarea for a receipt is destination-origin. The rail, pipeline and
water tables overlap the all-modes table; each archive URL covers one table.
"""
import calendar
from decimal import Decimal
from fractions import Fraction
import re

import forl_forecast as ff


TABLES = {"ptb": ("TNR", "pipeline_tanker_barge_rail"), "pipe": ("LMV", "pipeline"),
          "tb": ("BMV", "tanker_barge"), "rail": ("RAIL", "rail"), "netr": ("VNR", "all_modes_net_receipts")}
MISSING = {"-", "W"}  # No data reported and withheld, respectively.


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def movement(table, dimensions, value, unit):
    code, mode = TABLES[table]
    if dimensions["process"] != code or unit != "MBBL":
        unsupported("unrecognized EIA-13 process or monthly movement units")
    area = dimensions["duoarea"]
    if table == "netr":
        match = re.fullmatch(r"(R[1-5]0)-Z0P", area)
        if not match:
            unsupported("expected a PADD's net receipts from other PADDs")
        return {"mode": mode, "reporting_padd": match[1]}, "MonthlyNetInterPaddReceipts"
    # The tanker/barge table also publishes PADD 1A/1B/1C receipt detail.
    match = re.fullmatch(r"(R[1-5]0|R1[XYZ])-(R[1-5]0)", area)
    if not match or match[1] == match[2]:
        unsupported("unrecognized inter-PADD receipt pair")
    if value is not None and Decimal(value) < 0:
        unsupported("gross monthly movements must be nonnegative")
    return {"mode": mode, "origin_padd": match[2], "destination_padd": match[1]}, "MonthlyInterPaddReceipts"


DISTRICTS = ("R10", "R20", "R30", "R40", "R50")


def amount(value, days):
    """Represent ratios exactly, preserving a distinct missing state."""
    return {"quantity_kbbl": str(value) if value is not None else None,
            "daily_rate_kbbl_per_day": str(value / days) if value is not None else None}


def month_balance(rows, period, product, padd, *, require_lanes=True):
    """Compare inbound and outbound reported flows to each peer on a single mode table."""
    year, month = map(int, period.split("-"))
    days = calendar.monthrange(year, month)[1]
    lanes = {}
    for row in rows:
        if row["period"] != period or row["dimensions"]["product"] != product:
            continue
        origin, destination = row["origin_padd"], row["destination_padd"]
        # Restrict both endpoints so PADD 1A/1B/1C cannot duplicate PADD 1.
        if padd not in (origin, destination) or origin not in DISTRICTS or destination not in DISTRICTS:
            continue
        if (origin, destination) in lanes:
            unsupported("multiple publisher series claim the same product, PADD pair and month")
        lanes[origin, destination] = row
    if not lanes and require_lanes:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail=f"no reported inter-PADD lanes for {padd}, {product}, {period}")

    def direction(origin, destination):
        row = lanes.get((origin, destination))
        if row is None:
            return dict(status="absent_from_capture", series=None, **amount(None, days))
        if row["value"] is None:
            return dict(status="value_unavailable", series=row["series"], **amount(None, days))
        return dict(status="reported", series=row["series"], **amount(Fraction(row["value"]), days))

    peers = []
    totals = {"received": [], "shipped": []}
    for other in DISTRICTS:
        if other == padd:
            continue
        received, shipped = direction(other, padd), direction(padd, other)
        net = difference(received, shipped, "quantity_kbbl")
        peers.append({"counterparty_padd": other, "received": received, "shipped": shipped,
                      "net_received": amount(net, days)})
        for side, observation in (("received", received), ("shipped", shipped)):
            if observation["status"] == "reported":
                totals[side].append(Fraction(observation["quantity_kbbl"]))
    balance = {}
    for side, values in totals.items():
        subtotal = sum(values, Fraction(0)) if values else None
        balance[side] = {"reported_lanes": len(values), "expected_lanes": len(peers),
                         "reported_subtotal": amount(subtotal, days),
                         **amount(subtotal if len(values) == len(peers) else None, days)}
    net = difference(balance["received"], balance["shipped"], "quantity_kbbl")
    balance["net_received"] = amount(net, days)
    return {"period": period, "days_in_month": days, "counterparties": peers, "regional_balance": balance}


def difference(minuend, subtrahend, key):
    a, b = minuend[key], subtrahend[key]
    return Fraction(a) - Fraction(b) if a is not None and b is not None else None


def balance_change(before, after):
    """Compare like directions; each rate uses the day count of its own month."""
    def changes(old, new):
        out = {}
        def deltas(current, prior, keys):
            values = {}
            for key in keys:
                delta = difference(current, prior, key)
                values[key] = str(delta) if delta is not None else None
            return values

        keys = ("quantity_kbbl", "daily_rate_kbbl_per_day")
        for side in ("received", "shipped", "net_received"):
            out[side] = deltas(new[side], old[side], keys)
            if "modes" in new[side]:
                out[side]["modes"] = {
                    mode: deltas(point, old[side]["modes"][mode], (*keys, "share_of_published_all_modes"))
                    for mode, point in new[side]["modes"].items()}

        return out

    previous = {row["counterparty_padd"]: row for row in before["counterparties"]}
    return {"from_period": before["period"], "through_period": after["period"],
            "counterparties": [{"counterparty_padd": row["counterparty_padd"],
                                **changes(previous[row["counterparty_padd"]], row)} for row in after["counterparties"]],
            "regional_balance": changes(before["regional_balance"], after["regional_balance"])}


def attribute_modes(result, components, product, padd):
    """Compare constituent modes with the independently reported all-mode lane."""
    modes = ("pipeline", "tanker_barge", "rail")
    peers = {}
    for mode, snapshot in components.items():
        balance = month_balance(snapshot["rows"], result["period"], product, padd, require_lanes=False)
        peers[mode] = {row["counterparty_padd"]: row for row in balance["counterparties"]}
    for row in result["counterparties"]:
        for side in ("received", "shipped"):
            lane = row[side]
            total = lane["quantity_kbbl"]
            detail = {}
            observed = []
            for mode in modes:
                if mode not in peers:
                    point = dict(status="table_not_selected", series=None, **amount(None, result["days_in_month"]))
                else:
                    point = dict(peers[mode][row["counterparty_padd"]][side])
                value = point["quantity_kbbl"]
                if value is not None:
                    observed.append(Fraction(value))
                share = Fraction(value) / Fraction(total) if value is not None and total not in (None, "0") else None
                detail[mode] = dict(point, share_of_published_all_modes=str(share) if share is not None else None)
            residual = None
            if total is None:
                status = "all_modes_unavailable"
            elif len(observed) != len(modes):
                status = "incomplete_modal_coverage"
            else:
                residual = Fraction(total) - sum(observed)
                status = "matched" if residual == 0 else "different"
            lane["modes"] = detail
            lane["mode_reconciliation"] = {"status": status,
                                          "published_minus_components_kbbl": str(residual) if residual is not None else None}


def net_check(rows, period, product, padd, balance):
    """Cross-check the published regional net and the eight directional receipts in one unit."""
    matches = [row for row in rows if row["period"] == period and row["reporting_padd"] == padd
               and row["dimensions"]["product"] == product]
    if len(matches) > 1:
        unsupported("multiple publisher net-receipt series claim one PADD, product and month")
    days = balance["days_in_month"]
    published = None
    if matches and matches[0]["value"] is not None:
        published = Fraction(matches[0]["value"])
    calculated = balance["regional_balance"]["net_received"]["quantity_kbbl"]
    residual = None
    if published is None:
        status = "net_value_unavailable" if matches else "net_absent_from_capture"
    elif calculated is None:
        status = "incomplete_directional_coverage"
    else:
        residual = published - Fraction(calculated)
        status = "matched" if residual == 0 else "different"
    return {"status": status, "publisher_series": matches[0]["series"] if matches else None,
            "published_net_received": amount(published, days),
            "published_minus_calculated": amount(residual, days)}
