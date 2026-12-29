#!/usr/bin/env python3
"""RC-07: how often would the claim rule speak, with skill and without? Simulated weeks, scored by the rule itself.

  standing_claim_power.py [--runs N] [--weeks N]      prints the table that is stamped together with the rule

A simulated round is the hardest one for the rule: all its questions win and lose together. Forecast and baseline have
the same shape and stand on both sides of the middle, and the forecast leans the same way every week. The outcome is the
sum of one shock for each week between registration and release, so rounds that are open at the same time share shocks.
Without skill the shocks are as often up as down.

With skill, eleven questions a week are linked but not one: the baseline knows less than the forecast, both know how much.

This is a simulation and no theorem. The bound of 5% is proven in standing_claim.py; this shows that the code keeps it,
and how long a real advantage would take to show.
"""
import argparse
import json
import math
import os
import random
from bisect import bisect_right
from concurrent.futures import ProcessPoolExecutor
from fractions import Fraction
from operator import mul
from statistics import NormalDist

import standing_claim as claim

LEVELS = tuple(n / 20 for n in range(1, 20))
STAKES = tuple(float(s) for s in claim.STAKES)
FINE, FAR = 0.02, 6.0
QUESTIONS = 11


def grid_crps(values, y):
    """The CRPS in floating point, for scans only; the claim itself is computed in exact fractions."""
    total = max(values[0] - y, 0.0) + max(y - values[-1], 0.0)
    for p, q, a, b in zip(LEVELS, LEVELS[1:], values, values[1:]):
        if a == b:
            continue
        split = min(b, max(a, y))
        mid = p + (q - p) * (split - a) / (b - a)
        total += (split - a) * (p * p + p * mid + mid * mid) / 3
        u, v = 1 - mid, 1 - q
        total += (b - split) * (u * u + u * v + v * v) / 3
    return total


def table(lean):
    """The score of a round for every outcome from -FAR to FAR, by the rule's own exact arithmetic."""
    shape = [Fraction(round(NormalDist().inv_cdf(p) * 1000), 1000) for p in LEVELS]
    levels = [Fraction(n, 20) for n in range(1, 20)]
    half = Fraction(lean).limit_denominator(1000) / 2
    forecast, baseline = (levels, [v + half for v in shape]), (levels, [v - half for v in shape])
    scale, steps = claim.most_lost(forecast, baseline), round(2 * FAR / FINE)
    return [float(claim.score(forecast, baseline, Fraction(n, 50) - 6, scale)) for n in range(steps + 1)]


def claims(runs, weeks, seed, open_rounds, accounts, lean=1.0, drop_worst=0.0):
    """The week in which each simulated series of rounds first claims, None where it never does."""
    rng = random.Random(seed)
    scores = table(lean)
    last, reach = len(scores) - 1, accounts / float(claim.LEVEL)
    width = open_rounds ** -0.5
    cut = -2.0
    if drop_worst:
        # The planted fault: whoever runs this leaves out the rounds that lost most.
        drawn = sorted(scores[min(last, max(0, round((rng.gauss(0, 1) + FAR) / FINE)))] for _ in range(20_000))
        cut = drawn[bisect_right(drawn, drawn[int(drop_worst * len(drawn))]) - 1]
    factors = [[1 + s * x for s in STAKES] for x in scores]
    first = []
    for _ in range(runs):
        shocks = [rng.gauss(0, 1) for _ in range(weeks + open_rounds)]
        products = [[1.0] * len(STAKES) for _ in range(accounts)]
        spoken = None
        for week in range(weeks):
            y = width * sum(shocks[week:week + open_rounds])
            at = min(last, max(0, round((y + FAR) / FINE)))
            if scores[at] <= cut:
                continue
            own = products[week % accounts] = list(map(mul, products[week % accounts], factors[at]))
            if sum(own) >= reach * len(STAKES):
                spoken = week + 1
                break
        first.append(spoken)
    return first


def false_claims(**case):
    first = claims(**case)
    return sum(week is not None for week in first) / len(first)


def skilled_table(better):
    """[[score of a question] for every outcome] for each distance between the two medians, a tenth apart.

    The baseline's errors have a standard deviation of 1 and it says so; the forecast's are smaller by the share `better`
    and it says so too. Then its CRPS is lower by just that share, and the medians differ by the information that the
    baseline lacks."""
    shape = [Fraction(round(NormalDist().inv_cdf(p) * 1000), 1000) for p in LEVELS]
    levels, narrow = [Fraction(n, 20) for n in range(1, 20)], 1 - Fraction(better)
    forecast, out = [v * narrow for v in shape], []
    for tenth in range(round(FAR * 10) + 1):
        baseline = [v + Fraction(tenth, 10) for v in shape]
        scale = float(claim.most_lost((levels, forecast), (levels, baseline)))
        mine, other = [float(v) for v in forecast], [float(v) for v in baseline]
        outcomes = [float(narrow) * (n * FINE - FAR) for n in range(round(2 * FAR / FINE) + 1)]
        out.append([(grid_crps(other, y) - grid_crps(mine, y)) / scale for y in outcomes])
    return out


def skilled(runs, weeks, seed, better, open_rounds):
    """The week of the first claim in each run: 11 questions a week whose outcomes are linked (correlation one half)."""
    rng, scores = random.Random(seed), skilled_table(better)
    last, far, width = len(scores[0]) - 1, len(scores) - 1, open_rounds ** -0.5
    apart, half, first = (1 - (1 - float(better)) ** 2) ** 0.5, 0.5 ** 0.5, []
    for _ in range(runs):
        shocks = []
        for _ in range(weeks + open_rounds):
            common = rng.gauss(0, half)
            shocks.append([common + rng.gauss(0, half) for _ in range(QUESTIONS)])
        products, spoken = [[1.0] * len(STAKES) for _ in range(open_rounds)], None
        for week in range(weeks):
            x = 0.0
            for shock in map(sum, zip(*shocks[week:week + open_rounds])):
                between, y = rng.gauss(0, apart), width * shock
                y = y if between >= 0 else -y
                x += scores[min(far, round(abs(between) * 10))][min(last, max(0, round((y + FAR) / FINE)))]
            x /= QUESTIONS
            own = products[week % open_rounds] = [p * (1 + s * x) for p, s in zip(products[week % open_rounds], STAKES)]
            if sum(own) >= open_rounds / float(claim.LEVEL) * len(STAKES):
                spoken = week + 1
                break
        first.append(spoken)
    return first


def power(runs, weeks, seed):
    """When the rule claims a forecast whose CRPS is lower by 5, 10 or 20%, for one, two and three open rounds."""
    cases = [(better, open_rounds) for better in ("0.05", "0.10", "0.20") for open_rounds in (1, 2, 3)]
    with ProcessPoolExecutor(min(len(cases), os.cpu_count() or 1)) as pool:
        asked = [pool.submit(skilled, runs, weeks, seed, *case) for case in cases]
        found = [job.result() for job in asked]
    rows = []
    for (better, open_rounds), first in zip(cases, found):
        weeks_said = sorted(week if week is not None else math.inf for week in first)
        middle = weeks_said[(runs - 1) // 2]
        rows.append({"crps_lower_by": better, "rounds_open_at_once": open_rounds,
                     "median_weeks_to_the_claim": "never" if middle == math.inf else str(middle),
                     **{f"claimed_within_{n}_weeks": f"{sum(week <= n for week in weeks_said) / runs:.3f}"
                        for n in (26, 52, 104, 208) if n <= weeks}})
    return rows


def main(argv=None):
    parser = argparse.ArgumentParser(description="How often the claim rule speaks, with skill and without.")
    parser.add_argument("--runs", type=int, default=2_000)
    parser.add_argument("--weeks", type=int, default=416)
    parser.add_argument("--seed", type=int, default=20261228)
    a = parser.parse_args(argv)
    print(json.dumps({
        "runs": a.runs, "weeks": a.weeks, "seed": a.seed,
        "without_skill": {"weeks": 104, "all_questions_win_and_lose_together": True,
                          "claimed_with_two_open_rounds_and_two_accounts": f"{false_claims(runs=a.runs, weeks=104, seed=a.seed, open_rounds=2, accounts=2):.4f}"},
        "with_skill": {"questions_a_week": QUESTIONS, "correlation_within_a_week": "0.5", "errors": "normal",
                       "rows": power(a.runs, a.weeks, a.seed)}}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
