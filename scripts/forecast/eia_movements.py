"""Interpret the EIA-13 monthly inter-PADD movements tables.

EIA's duoarea for a receipt is destination-origin. The rail, pipeline and
water tables overlap the all-modes table; each archive URL covers one table.
"""
from decimal import Decimal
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
