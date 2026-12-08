"""Versioned calendar-month models for reported EPA RIN generation (F6).

The 60-month training window includes the anchor. Twelve additional months
provide seasonal support. For each horizon h=1..12 the same 60-h matched
origins train each model, so the minimum is 48 errors. No missing month is
imputed, and early source gaps outside the active 72-month window do not
prevent a sufficiently complete modern series from being used.
"""
import datetime as dt
import re
from decimal import Decimal, ROUND_HALF_EVEN, localcontext

import forl_forecast as ff

VERSION = "forl.monthly-rin-models@1"
TRAINING_MONTHS = 60
SEASONAL_MONTHS = 12
MINIMUM_ERRORS = 48
LEVELS = [f"{i / 100:.2f}" for i in range(5, 100, 5)]
ENTRANT = {"kind": "ModelVersion", "id": "forl-wk0-monthly-seasonal-rw:v1"}
BASELINE = {"kind": "ModelVersion", "id": "forl-baseline-monthly-seasonal-naive:v1"}
MODEL_FIELDS = ("method", "point", "n", "anchor_month", "target_month", "horizon_months", "history",
                "version", "training_months", "seasonal_lag_months", "minimum_errors")


def refused(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def month(value):
    """Return the first calendar day; reject dates disguised as monthly labels."""
    if not isinstance(value, str) or re.fullmatch(r"[0-9]{4}-[0-9]{2}", value) is None:
        refused("monthly target must be a YYYY-MM calendar month")
    try:
        return dt.date.fromisoformat(value + "-01")
    except ValueError:
        refused("invalid calendar month")


def label(value):
    return f"{value.year:04d}-{value.month:02d}"


def shift(value, count):
    if not isinstance(value, dt.date) or value.day != 1 or type(count) is not int:
        refused("calendar arithmetic requires the first day of a month and an integer offset")
    serial = value.year * 12 + value.month - 1 + count
    try:
        return dt.date(serial // 12, serial % 12 + 1, 1)
    except ValueError:
        refused("calendar month arithmetic is outside the supported date range")


def distance(later, earlier):
    return (later.year - earlier.year) * 12 + later.month - earlier.month


def horizon(value):
    """A whole UTC calendar month, with an exclusive next-month endpoint."""
    start = month(value) if isinstance(value, str) else value
    return {"start": start.isoformat() + "T00:00:00Z", "end": shift(start, 1).isoformat() + "T00:00:00Z"}


def validate_horizon(value, reporting_month):
    expected = horizon(reporting_month)
    if value != expected:
        refused("monthly horizon must cover its exact UTC calendar month, ending at the next month's start")
    return ff.epoch(expected["start"]), ff.epoch(expected["end"])


def history(series, anchor):
    """Validate unique finite counts and the active 72-month continuous history."""
    if (not series or not isinstance(anchor, dt.date) or anchor.day != 1
            or any(not isinstance(day, dt.date) or day.day != 1 or not isinstance(value, Decimal)
                   or not value.is_finite() or value < 0 or value != value.to_integral_value()
                   for day, value in series)
            or len({day for day, _ in series}) != len(series)
            or series != sorted(series) or series[-1][0] != anchor):
        refused("RIN model history must be unique, ordered calendar months of finite nonnegative counts")
    values = dict(series)
    start = shift(anchor, -(TRAINING_MONTHS + SEASONAL_MONTHS - 1))
    missing = [label(shift(start, i)) for i in range(TRAINING_MONTHS + SEASONAL_MONTHS)
               if shift(start, i) not in values]
    if missing:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="monthly model requires 72 consecutive numeric months; missing months are not zero",
                         missing_reporting_months=missing)
    return values


def quantiles(point, errors):
    point = Decimal(point)
    errors = [Decimal(value) for value in errors]
    ordered = sorted(errors)
    out = []
    # Source counts are integers, but type-7 interpolation can be fractional.
    # Extra precision avoids context-dependent rounding even for large counts.
    precision = max(50, max(len(str(abs(value.to_integral_value()))) for value in [point, *errors]) + 20)
    with localcontext() as ctx:
        ctx.prec = precision
        for level in LEVELS:
            index = (len(ordered) - 1) * Decimal(level)
            lower = int(index)
            upper = min(lower + 1, len(ordered) - 1)
            value = point + ordered[lower] + (ordered[upper] - ordered[lower]) * (index - lower)
            out.append(str(max(Decimal(0), value).quantize(Decimal(1), rounding=ROUND_HALF_EVEN)))
    return out


def models(series, anchor, target, decimals=0):
    """SeasonalNaive and seasonal random walk, using 12 exact calendar months."""
    if type(decimals) is not int or decimals != 0:
        refused("reported RIN counts require decimals=0")
    if (not isinstance(target, dt.date) or target.day != 1
            or not isinstance(anchor, dt.date) or anchor.day != 1):
        refused("RIN target and anchor must be calendar months")
    h = distance(target, anchor)
    if not 1 <= h <= SEASONAL_MONTHS:
        refused("monthly model horizon must be between one and twelve calendar months")
    values = {period: int(value) for period, value in history(series, anchor).items()}
    start = shift(anchor, -(TRAINING_MONTHS - 1))
    seasonal, entrant = [], []
    for i in range(TRAINING_MONTHS - h):
        origin = shift(start, i)
        resolved = shift(origin, h)
        seasonal.append(values[resolved] - values[shift(resolved, -SEASONAL_MONTHS)])
        entrant.append((values[resolved] - values[origin])
                       - (values[shift(resolved, -SEASONAL_MONTHS)] - values[shift(origin, -SEASONAL_MONTHS)]))
    if min(len(seasonal), len(entrant)) < MINIMUM_ERRORS:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="fewer than 48 matched monthly errors")
    p_seasonal = values[shift(target, -SEASONAL_MONTHS)]
    p_entrant = values[anchor] + p_seasonal - values[shift(anchor, -SEASONAL_MONTHS)]
    metadata = {"anchor_month": label(anchor), "target_month": label(target), "horizon_months": h,
                "history": f"{label(start)} to {label(anchor)}", "version": VERSION,
                "training_months": TRAINING_MONTHS, "seasonal_lag_months": SEASONAL_MONTHS,
                "minimum_errors": MINIMUM_ERRORS}
    return {
        "SeasonalNaive": {"point": str(p_seasonal), "values": quantiles(p_seasonal, seasonal), "n": len(seasonal),
                          "method": "value twelve calendar months before target plus empirical quantiles of "
                                    "matched twelve-month differences; integer RIN counts, half-even rounding", **metadata},
        "Entrant": {"point": str(p_entrant), "values": quantiles(p_entrant, entrant), "n": len(entrant),
                    "method": f"seasonal random walk: anchor plus last year's same {h}-calendar-month change; "
                              "empirical quantiles of its own matched errors; integer RIN counts, half-even "
                              "rounding; uncalibrated", **metadata},
    }
