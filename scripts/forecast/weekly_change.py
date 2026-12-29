#!/usr/bin/env python3
"""RC-07: FORL's forecast of a weekly series of EIA's petroleum report, a few weeks ahead, from that series alone.

The change from the last known week t to the target t + h is a straight line in five numbers known at t:

  season      the mean change over the same h weeks of the last five years, each year at three starts a week apart
  level       this week's value minus the mean of the same season in the last five years (three weeks, two apart, each year)
  half_year   this week's value minus the mean of the last 26 weeks
  last_1/2    the change over the last week, and over the last two

Its coefficients come from the last ten years by least squares, each held back a little (ridge, a tenth of its own sum of
squares; the constant is not held back). The distribution is the forecast plus the errors that the same line made in those
ten years. Errors from within eight weeks of the target's season count three times.

Why: the forecast of round 1 added last year's change in full to the last value, and with it last year's noise. Persistence
beat it on 9 of 11 questions. The form above was chosen on target weeks up to 2019 only, and judged once on those from 2020
to 18 December 2026: 0.912 of persistence's loss, where round 1's model has 1.319 (evidence/RC-07/NOTES.md).

Everything is exact arithmetic on fractions, so a replay gives the same digits on every machine.

  weekly_change.py backtest WPSR_LEGACY.zip --week FRIDAY --first DAY --until DAY
      CRPS of both of FORL's models and of both baselines, on the history in an archived edition of the weekly report
"""
import argparse
import datetime as dt
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from decimal import Decimal
from fractions import Fraction

MODEL = {"kind": "ModelVersion", "id": "forl-weekly-change:v1"}
YEARS, YEAR, HALF, FIT = 5, 52, 26, 520
RIDGE = Fraction(1, 10)
NEAR, NEAR_COUNTS = 8, 3
LEAST = 100  # rows, as in the ledger's other weekly models
NAMES = ("constant", "season", "level", "half_year", "last_1", "last_2")
METHOD = ("last value plus a ridge line in the usual seasonal change, the distance from the seasonal and from the 26-week "
          "level and the last two changes, fitted on the last {} weeks; quantiles of its own errors, those of the same "
          "season counted three times")


def row(v, s, h):
    """The six columns for week s, from values up to s only; None where the history before it is too short."""
    if s - YEARS * YEAR - 2 < 0:
        return None
    changes = [v[s - YEAR * k + d + h] - v[s - YEAR * k + d] for k in range(1, YEARS + 1) for d in (-1, 0, 1)]
    usual = [v[s - YEAR * k + d] for k in range(1, YEARS + 1) for d in (-2, 0, 2)]
    return (Fraction(1), sum(changes) / len(changes), v[s] - sum(usual) / len(usual),
            v[s] - sum(v[s - HALF + 1:s + 1]) / HALF, v[s] - v[s - 1], v[s] - v[s - 2])


def solve(a, b):
    """Gauss and Jordan on fractions."""
    n = len(b)
    m = [list(line) + [rhs] for line, rhs in zip(a, b)]
    for i in range(n):
        at = next((j for j in range(i, n) if m[j][i] != 0), None)
        if at is None:
            raise ZeroDivisionError("the last ten years do not determine the line")
        m[i], m[at] = m[at], m[i]
        head = m[i][i]
        m[i] = [x / head for x in m[i]]
        for j in range(n):
            if j != i and m[j][i] != 0:
                part = m[j][i]
                m[j] = [x - part * y for x, y in zip(m[j], m[i])]
    return [line[n] for line in m]


def quantile(errors, level):
    """Of [(value, weight)] in order: each value stands at the middle of its own weight, straight lines between them."""
    total, before, last = sum(w for _, w in errors), Fraction(0), None
    for value, weight in errors:
        at = (before + Fraction(weight, 2)) / total
        if at >= level:
            return value if last is None else last[1] + (value - last[1]) * (level - last[0]) / (at - last[0])
        last, before = (at, value), before + weight
    return last[1]


def predict(values, h, levels):
    """The point and the quantiles h weeks after the last of the values, and how many past weeks they rest on."""
    v = [Fraction(x) for x in values]
    t = len(v) - 1
    now = row(v, t, h)
    past = [(s, row(v, s, h)) for s in range(max(0, t - h - FIT + 1), t - h + 1)]
    past = [(s, x, v[s + h] - v[s]) for s, x in past if x is not None]
    if now is None or len(past) < LEAST:
        raise ValueError(f"fewer than {LEAST} past weeks with five years before them")
    k = len(NAMES)
    a = [[sum(x[i] * x[j] for _, x, _ in past) for j in range(k)] for i in range(k)]
    for i in range(1, k):
        a[i][i] *= 1 + RIDGE
    line = solve(a, [sum(x[i] * y for _, x, y in past) for i in range(k)])
    point = v[t] + sum(c * x for c, x in zip(line, now))
    errors = []
    for s, x, y in past:
        away = (t - s) % YEAR
        errors.append((y - sum(c * z for c, z in zip(line, x)), NEAR_COUNTS if min(away, YEAR - away) <= NEAR else 1))
    errors.sort()
    return point, [point + quantile(errors, Fraction(level)) for level in levels], len(past), line


def text(value, decimals):
    """Rounded to the question's decimals, halves to even; no quantity here is below zero."""
    scaled = max(value, Fraction(0)) * 10**decimals
    return str(Decimal(round(scaled)).scaleb(-decimals))


def model(series, anchor, target, step_days, decimals, levels):
    """The entry `Entrant` of the ledger's models: series is [(date, Decimal)] on a weekly grid without a gap."""
    rows = [(day, value) for day, value in series if day <= anchor]
    step, h = dt.timedelta(days=step_days), (target - anchor).days // step_days
    if (step_days != 7 or h < 1 or (target - anchor).days % step_days or not rows or rows[-1][0] != anchor
            or any(b[0] - a[0] != step for a, b in zip(rows, rows[1:]))):
        raise ValueError("the weekly model needs every week up to the anchor and a target whole weeks later")
    point, values, n, _ = predict([value for _, value in rows], h, levels)
    first = rows[len(rows) - 1 - h - (n - 1)][0]
    return {"point": text(point, decimals), "values": [text(value, decimals) for value in values], "n": n,
            "method": METHOD.format(n), "anchor_week": anchor.isoformat(), "target_week": target.isoformat(),
            "horizon_weeks": h, "history": f"{first.isoformat()} to {anchor.isoformat()}"}


# ---------------------------------------------------------------------------------------------------------------
# How good is it on weeks it was not chosen on?

def judge(job):
    """[(target week, {model: (CRPS, score of the claim rule against each baseline)})] of one series."""
    import standing_claim as claim
    import wk0_registrations as wk
    from round1_scores import crps
    name, rows, first, until, h, every = job
    series = [(day, Decimal(str(value))) for day, value in rows]
    decimals, out = (1 if "YUP" in name else 0), []
    for t in range(YEARS * YEAR + 1 + h + LEAST, len(series) - h):
        anchor, target = series[t][0], series[t + h][0]
        if not first <= target <= until or target.toordinal() // 7 % every:
            continue
        known = series[:t + 1]
        made = wk.models(known, anchor, target, 7, decimals)
        grids = {"FORL's old model": made["Entrant"], "Persistence": made["Persistence"], "SeasonalNaive": made["SeasonalNaive"],
                 "FORL's model": model(known, anchor, target, 7, decimals, wk.LEVELS)}
        grids = {who: (wk.LEVELS, grid["values"]) for who, grid in grids.items()}
        y = str(series[t + h][1])
        lost = {who: float(crps(*grid, y)) for who, grid in grids.items()}
        won = {who: {base: str(claim.score(grids[who], grids[base], y)) for base in claim.BASELINES}
               for who in ("FORL's old model", "FORL's model")}
        inside = Decimal(grids["FORL's model"][1][0]) <= series[t + h][1] <= Decimal(grids["FORL's model"][1][-1])
        out.append((target.isoformat(), lost, won, inside))
    return name, out


def backtest(path, week, first, until, h, every, only):
    import standing_claim as claim
    import wpsr_history_workbook as workbook
    with open(path, "rb") as file:
        data = workbook.table(file.read(), week)
    jobs = [(name, rows, first, until, h, every) for name, rows in data.items() if not only or name in only]
    with ProcessPoolExecutor(min(len(jobs), os.cpu_count() or 1, 12)) as pool:
        found = dict(pool.map(judge, jobs))
    models = ("FORL's old model", "Persistence", "SeasonalNaive", "FORL's model")
    report = {"weeks": [min(r[0][0] for r in found.values()), max(r[-1][0] for r in found.values())], "horizon_weeks": h, "series": {}}
    for name, rows in found.items():
        mean = {who: sum(r[1][who] for r in rows) / len(rows) for who in models}
        report["series"][name] = {"weeks": len(rows), **{who: round(mean[who] / mean["Persistence"], 4) for who in models},
                                  "inside_5_to_95": round(sum(r[3] for r in rows) / len(rows), 3)}
    table = report["series"].values()
    report["mean"] = {who: round(sum(r[who] for r in table) / len(table), 4) for who in models}
    # What the claim rule would have said, had a round been registered every week since the first.
    weeks = sorted(set.intersection(*(set(r[0] for r in rows) for rows in found.values())))
    by_week = {name: {r[0]: r[2] for r in rows} for name, rows in found.items()}
    report["claim"] = {"weeks": len(weeks)}
    if not weeks:
        return report
    for who in ("FORL's old model", "FORL's model"):
        for base in claim.BASELINES:
            rounds = [(n, claim.round_score([Fraction(by_week[name][week][who][base]) for name in by_week]))
                      for n, week in enumerate(weeks)]
            spoken = None
            for number, path_ in claim.accounts(rounds).items():
                at = next((i for i, value in enumerate(path_) if value >= claim.REACH), None)
                if at is not None:
                    n = number + claim.ACCOUNTS * at
                    spoken = n if spoken is None else min(spoken, n)
            report["claim"][f"{who} against {base}"] = {
                "mean_score_of_a_round": round(float(sum(x for _, x in rounds) / len(rounds)), 4),
                "claims_after_weeks": None if spoken is None else spoken + 1}
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("backtest",))
    parser.add_argument("history", help="the archived wpsr_legacy.zip")
    parser.add_argument("--week", required=True, help="the last week of that edition")
    parser.add_argument("--first", required=True, type=dt.date.fromisoformat)
    parser.add_argument("--until", required=True, type=dt.date.fromisoformat)
    parser.add_argument("--horizon", type=int, default=2)
    parser.add_argument("--every", type=int, default=1)
    parser.add_argument("--only", nargs="*")
    a = parser.parse_args(argv)
    print(json.dumps(backtest(a.history, a.week, a.first, a.until, a.horizon, a.every, a.only), indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
