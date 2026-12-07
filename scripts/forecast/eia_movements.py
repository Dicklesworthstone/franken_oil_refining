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


def month_balance(rows, period, product, padd):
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
    if not lanes:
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
        for side in ("received", "shipped", "net_received"):
            values = {}
            for key in ("quantity_kbbl", "daily_rate_kbbl_per_day"):
                delta = difference(new[side], old[side], key)
                values[key] = str(delta) if delta is not None else None
            out[side] = values
        return out

    previous = {row["counterparty_padd"]: row for row in before["counterparties"]}
    return {"from_period": before["period"], "through_period": after["period"],
            "counterparties": [{"counterparty_padd": row["counterparty_padd"],
                                **changes(previous[row["counterparty_padd"]], row)} for row in after["counterparties"]],
            "regional_balance": changes(before["regional_balance"], after["regional_balance"])}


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
