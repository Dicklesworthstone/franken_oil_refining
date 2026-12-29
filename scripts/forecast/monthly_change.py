#!/usr/bin/env python3
"""FORL's monthly model for the renewable fuel credits (RINs) that EPA reports by class (RC-07).

The forecast is the last month plus a line in five numbers known by then: last year's change over the same months, the mean of
the last two years' changes, the distance from the mean of the last twelve months, the distance from the same month last year,
and the last change. The line is fitted by least squares on the last ten years of the same series, with a tenth of each
column's own sum of squares added to hold it back. The distribution is the forecast plus the line's own errors. All of it is
exact arithmetic on EPA's integers, so the archive gives the same digits on every machine.

The ledger's first monthly model, last month plus last year's change, lost 31% more than the seasonal naive on target months up
to 2021. The form above was chosen on those months only; `backtest` judges it on later ones.

  monthly_change.py backtest FOLDER --first YYYY-MM --until YYYY-MM [--horizon MONTHS]
      CRPS of both of FORL's models relative to the seasonal naive. The folder holds EPA's monthly editions as YYYY-MM.csv. Each
      forecast sees one edition only, as EPA published it then, and is scored on the first edition that counts its target month.
"""
import argparse
import hashlib
import json
from pathlib import Path
import sys
from concurrent.futures import ProcessPoolExecutor
from decimal import Decimal
from fractions import Fraction

import monthly_rin_models as monthly
import weekly_change

MODEL = {"kind": "ModelVersion", "id": "forl-monthly-change:v1"}
VERSION = "forl.monthly-change@1"
YEAR, FIT, LEAST = 12, 120, 36
AHEAD = 2  # Months from the newest count to the target, in the rounds and in the judgment.
METHOD = ("last month plus a ridge line in last year's change, the mean change of two years, the distance from the last twelve "
          "months' mean and from the same month last year, and the last change, fitted on the last {} months; quantiles of its "
          "own errors; integer RIN counts, half-even rounding")


def row(v, s, h):
    """The six columns for month s, from values up to s only; None where the history before it is too short."""
    if s < 2 * YEAR:
        return None
    season, before = v[s + h - YEAR] - v[s - YEAR], v[s + h - 2 * YEAR] - v[s - 2 * YEAR]
    return (Fraction(1), season, (season + before) / 2, v[s] - sum(v[s - YEAR + 1:s + 1]) / YEAR, v[s] - v[s - YEAR], v[s] - v[s - 1])


def predict(values, h, levels):
    """The point and the quantiles h months after the last of the values, and how many past months they rest on."""
    v = [Fraction(x) for x in values]
    t = len(v) - 1
    now = row(v, t, h)
    past = [(row(v, s, h), v[s + h] - v[s]) for s in range(max(0, t - h - FIT + 1), t - h + 1)]
    past = [(x, y) for x, y in past if x is not None]
    if now is None or len(past) < LEAST:
        raise ValueError(f"fewer than {LEAST} past months with two years before them")
    k = len(now)
    a = [[sum(x[i] * x[j] for x, _ in past) for j in range(k)] for i in range(k)]
    for i in range(1, k):
        a[i][i] *= 1 + weekly_change.RIDGE
    line = weekly_change.solve(a, [sum(x[i] * y for x, y in past) for i in range(k)])
    point = v[t] + sum(c * x for c, x in zip(line, now))
    errors = sorted((y - sum(c * z for c, z in zip(line, x)), 1) for x, y in past)
    return point, [point + weekly_change.quantile(errors, Fraction(level)) for level in levels], len(past)


def unbroken(series, anchor):
    """The months up to the anchor that follow each other without a gap. A missing month is not zero."""
    rows = [(day, value) for day, value in series if day <= anchor]
    first = len(rows) - 1
    while first > 0 and monthly.distance(rows[first][0], rows[first - 1][0]) == 1:
        first -= 1
    return rows[first:]


def model(series, anchor, target):
    """The entry `Entrant` of the ledger's monthly models: series is [(first day of a month, Decimal)] in order."""
    rows, h = unbroken(series, anchor), monthly.distance(target, anchor)
    if not 1 <= h <= YEAR or not rows or rows[-1][0] != anchor:
        raise ValueError("the monthly model needs the anchor month and a target one to twelve months later")
    point, values, n = predict([value for _, value in rows], h, monthly.LEVELS)
    first = rows[len(rows) - 1 - h - (n - 1)][0]
    return {"point": weekly_change.text(point, 0), "values": [weekly_change.text(value, 0) for value in values], "n": n,
            "method": METHOD.format(n), "anchor_month": monthly.label(anchor), "target_month": monthly.label(target), "horizon_months": h,
            "history": f"{monthly.label(first)} to {monthly.label(anchor)}", "version": VERSION, "training_months": FIT,
            "seasonal_lag_months": YEAR, "minimum_errors": LEAST}


# ---------------------------------------------------------------------------------------------------------------
# How good is it on months it was not chosen on?

def judge(job):
    """[(target month, {model: CRPS}, whether the outcome lay between the 5% and the 95% quantile)] of one class; and the months left out."""
    import forl_forecast as ff
    from round1_scores import crps
    editions, first, until, h = job
    out, left = [], []
    for i in range(monthly.distance(until, first) + 1):
        target = monthly.shift(first, i)
        anchor = monthly.shift(target, -h)
        outcome, known = editions.get(target, {}).get(target), sorted(editions.get(anchor, {}).items())
        try:
            if outcome is None or not known:
                raise ValueError("no edition, or no count of this month in it")
            made = monthly.models(known, anchor, target)
            grids = {"FORL's old model": made["Entrant"]["values"], "SeasonalNaive": made["SeasonalNaive"]["values"],
                     "FORL's model": model(known, anchor, target)["values"]}
        except (ValueError, ff.Refused):
            left.append(monthly.label(target))
            continue
        lost = {who: float(crps(monthly.LEVELS, grid, str(outcome))) for who, grid in grids.items()}
        out.append((monthly.label(target), lost, Decimal(grids["FORL's model"][0]) <= outcome <= Decimal(grids["FORL's model"][-1])))
    return out, left


def completeness(editions, until):
    """EPA's first count of a month over the count one edition later: the median of the last twelve months up to `until` that have both."""
    ratios = []
    for month in sorted(editions):
        first, second = editions[month].get(month), editions.get(monthly.shift(month, 1), {}).get(month)
        if month <= until and first is not None and second:
            ratios.append(first / second)
    last = sorted(ratios[-YEAR:])
    return round(float((last[(len(last) - 1) // 2] + last[len(last) // 2]) / 2), 3) if last else None


def backtest(folder, first, until, h, codes=("3", "4", "5", "6")):
    import epa_rins as epa
    import forl_forecast as ff
    by_code, digest, unread = {code: {} for code in codes}, hashlib.sha256(), []
    for path in sorted(Path(folder).glob("*.csv")):
        data = path.read_bytes()
        digest.update(f"{path.stem} {hashlib.sha256(data).hexdigest()}\n".encode())
        try:
            rows = epa.parse_payload(data, path.stem)["rows"]
        except ff.Refused:  # Before June 2019 EPA's files had other columns.
            unread.append(path.stem)
            continue
        for r in rows:
            if r["rin_quantity"] is not None and r["d_code"] in by_code:
                by_code[r["d_code"]].setdefault(monthly.month(path.stem), {})[monthly.month(r["period"])] = Decimal(r["rin_quantity"])
    jobs = [(by_code[code], monthly.month(first), monthly.month(until), h) for code in codes]
    with ProcessPoolExecutor(len(jobs)) as pool:
        found = dict(zip(codes, pool.map(judge, jobs)))
    models = ("FORL's old model", "SeasonalNaive", "FORL's model")
    table = {}
    for code, (rows, left) in found.items():
        mean = {who: sum(lost[who] for _, lost, _ in rows) / len(rows) for who in models} if rows else None
        table["D" + code] = {"months": len(rows), "left_out": left, "first_over_second_count": completeness(by_code[code], monthly.month(until))} | ({} if not rows else {
            "from": rows[0][0], "to": rows[-1][0], **{who: round(mean[who] / mean["SeasonalNaive"], 4) for who in models},
            "inside_5_to_95": round(sum(inside for _, _, inside in rows) / len(rows), 3)})
    judged = [r for r in table.values() if r["months"]]
    return {"editions_sha256": digest.hexdigest(), "editions_not_read": unread, "horizon_months": h, "outcome": "EPA's first count of the month", "series": table,
            "mean": {who: round(sum(r[who] for r in judged) / len(judged), 4) for who in models} if judged else {}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["backtest"])
    parser.add_argument("editions", help="a folder with EPA's monthly editions, YYYY-MM.csv")
    parser.add_argument("--first", required=True)
    parser.add_argument("--until", required=True)
    parser.add_argument("--codes", nargs="+", default=["3", "4", "5", "6"], help="the classes, D3 to D7 without the D")
    parser.add_argument("--horizon", type=int, default=AHEAD, help="months from the newest one that EPA had counted to the target")
    a = parser.parse_args(argv)
    print(json.dumps(backtest(a.editions, a.first, a.until, a.horizon, a.codes), indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
