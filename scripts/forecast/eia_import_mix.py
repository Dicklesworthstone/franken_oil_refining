"""Reconcile EIA-09 imported customs receipts for one aggregate destination."""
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
    return {"period": period, "total_reported_quantity": str(total), "grades": grades,
            "grades_without_world_row": sorted(GRADES.keys() - world.keys()),
            "countries": components(countries, total, "originId")}
