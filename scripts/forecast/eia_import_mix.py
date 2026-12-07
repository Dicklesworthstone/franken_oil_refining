"""Reconcile EIA-09 imported customs receipts for one aggregate destination."""
import calendar
from collections import defaultdict
from fractions import Fraction
import re

import forl_forecast as ff


# EIA API v2 crude-oil-imports/facet/gradeId, mutually exclusive publisher classes.
GRADES = {"HSO": "Heavy Sour", "HSW": "Heavy Sweet", "MED": "Medium", "LSO": "Light Sour", "LSW": "Light Sweet"}


def validate_query(params):
    """Country composition needs the full country population and the publisher's independent world totals."""
    origin_types = set()
    for key, values in params.items():
        if key.startswith("facets"):
            match = re.fullmatch(r"facets\[(destinationType|destinationId|originType)\]\[\d*\]", key)
            if match is None:
                raise ff.Refused(902, "input_schema_unsupported", 5,
                                 detail="import mix requires an archive query without grade or origin-ID filters")
            if match[1] == "originType":
                origin_types.update(values)
        elif key not in {"frequency", "length", "offset", "start", "end", "data[]", "data[0]"} and not re.fullmatch(
                r"sort\[\d+\]\[(column|direction)\]", key):
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="unsupported import mix query parameter", key=key)
    if origin_types and not {"WORLD", "CTY"} <= origin_types:
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="capture WORLD and CTY origins together")


def components(amounts, denominator, id_field):
    return [{id_field: key, "quantity": str(amount), "share": str(amount / denominator) if denominator else None}
            for key, amount in sorted(amounts.items())]


def monthly_mix(rows, period, destination):
    world = {}
    country_grades = defaultdict(Fraction)
    countries = defaultdict(Fraction)
    cells = {}
    for row in rows:
        dim = row["dimensions"]
        if (row["period"] != period or dim["destinationType"] != destination["destinationType"]
                or dim["destinationId"] != destination["destinationId"] or dim["originType"] not in {"CTY", "WORLD"}):
            continue
        grade = dim["gradeId"]
        if grade not in GRADES:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="unrecognized EIA import grade", gradeId=grade)
        if row["value"] is None:
            raise ff.Refused(506, "input_missing_or_unreadable", 5, period=period, dimensions=dim,
                             detail="suppressed or missing quantity prevents a complete import composition")
        quantity = Fraction(row["value"])
        if quantity < 0:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail="negative imported receipt quantity")
        if dim["originType"] == "WORLD":
            if dim["originId"] != "WORLD":
                raise ff.Refused(902, "input_schema_unsupported", 5, detail="unrecognized world origin")
            world[grade] = quantity
        else:
            cells[dim["originId"], grade] = quantity
            countries[dim["originId"]] += quantity
            country_grades[grade] += quantity
    if not world:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="no WORLD observations for this destination/month")
    for grade in sorted(world.keys() | country_grades.keys()):
        # A published zero world total may legitimately have no country rows.
        if grade not in world or world[grade] != country_grades.get(grade, 0):
            raise ff.Refused(902, "input_schema_unsupported", 5, gradeId=grade,
                             detail="country receipts do not reconcile to the published world grade total")
    total = sum(world.values(), Fraction(0))
    grades = components(world, total, "gradeId")
    for grade in grades:
        grade["gradeName"] = GRADES[grade["gradeId"]]
    # Marginals alone hide substitution between countries shipping the same grade.
    country_grades_report = [{"originId": origin, "gradeId": grade, "quantity": str(amount),
                              "share_of_destination": str(amount / total) if total else None,
                              "share_of_grade": str(amount / world[grade]) if world[grade] else None,
                              "share_of_origin": str(amount / countries[origin]) if countries[origin] else None}
                             for (origin, grade), amount in sorted(cells.items())]
    return {"period": period, "total_reported_quantity": str(total), "grades": grades,
            "country_grades": country_grades_report,
            "grades_without_world_row": sorted(GRADES.keys() - world.keys()),
            "countries": components(countries, total, "originId")}


def receipt_change(before, after):
    """Changes in composition of the reported, cross-checked country and grade populations."""
    def days(period):
        year, month = map(int, period.split("-"))
        return calendar.monthrange(year, month)[1]

    old_total = Fraction(before["total_reported_quantity"])
    new_total = Fraction(after["total_reported_quantity"])

    def amounts(mix, key, identities):
        return {tuple(row[k] for k in identities): Fraction(row["quantity"]) for row in mix[key]}

    grade_ids = ("gradeId",)
    old_grades, new_grades = amounts(before, "grades", grade_ids), amounts(after, "grades", grade_ids)

    def changes(key, *identities):
        old, new = amounts(before, key, identities), amounts(after, key, identities)
        rows = []
        for code in sorted(old.keys() | new.keys()):
            a, b = old.get(code, Fraction(0)), new.get(code, Fraction(0))
            pp = 100 * (b / new_total - a / old_total) if old_total and new_total else None
            row = dict(zip(identities, code))
            row.update(before_quantity=str(a) if code in old else None, after_quantity=str(b) if code in new else None,
                       reported_quantity_change=str(b - a),
                       share_change_percentage_points=str(pp) if pp is not None else None)
            if key == "country_grades":
                grade = (row["gradeId"],)
                prior, current = old_grades.get(grade), new_grades.get(grade)
                grade_pp = 100 * (b / current - a / prior) if prior and current else None
                row["share_of_grade_change_percentage_points"] = str(grade_pp) if grade_pp is not None else None
            rows.append(row)
        return rows

    before_days, after_days = days(before["period"]), days(after["period"])
    old_rate, new_rate = old_total / before_days, new_total / after_days
    return {"before_period": before["period"], "after_period": after["period"],
            "before_total_reported_quantity": str(old_total), "after_total_reported_quantity": str(new_total),
            "reported_quantity_change": str(new_total - old_total), "before_days": before_days, "after_days": after_days,
            "daily_rate_unit": "thousand barrels per calendar day", "before_average_daily_rate": str(old_rate),
            "after_average_daily_rate": str(new_rate), "average_daily_rate_change": str(new_rate - old_rate),
            "countries": changes("countries", "originId"), "grades": changes("grades", "gradeId"),
            "country_grades": changes("country_grades", "originId", "gradeId")}
