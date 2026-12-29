#!/usr/bin/env python3
"""RC-07: when may FORL say that its weekly forecasts beat a baseline? The rule, fixed before the first round that counts.

One question: let d be the baseline's CRPS minus the forecast's, and W the most the forecast could lose to the baseline
over every possible outcome. W is known at registration. The question scores x = d / W, which is never below -1.
One round: the average of x over all its questions. One that was not registered counts -1. All resolve in one release.
One account: the average, over 19 fixed stakes s from 0.05 to 0.95, of the products of (1 + s times a round's score).

If in no round the forecast was expected to beat the baseline, given what was known at registration, an account reaches
C with probability at most 1/C, however often anyone looks, as long as each of its rounds is registered after its last
one resolved. A round looks into the week after next, so two rounds are open at once and two accounts take turns.
FORL claims only when one of them reaches 40: each does so by luck with probability at most 1/40, the two together 5%.

The claim says that the forecast was expected to beat the baseline in at least one round. It says neither by how much
nor that it does so on average. Everything here is exact arithmetic on fractions; nothing is fitted or tuned.
"""
from bisect import bisect_left, bisect_right
from fractions import Fraction

from round1_scores import crps

STAKES = tuple(Fraction(n, 20) for n in range(1, 20))
ACCOUNTS = 2
LEVEL = Fraction(1, 20)
REACH = ACCOUNTS / LEVEL
STEP = Fraction(1, 10**12)
BASELINES = ("SeasonalNaive", "Persistence")
LEAD_WEEKS = 2
RECORDED_WITHIN = 21  # days after the end of the target week


def exact(distribution):
    return tuple([Fraction(v) for v in column] for column in distribution)


def limits(levels, values, y):
    """The registered distribution function just below y and at y: linear between quantiles, masses at both ends."""
    if y < values[0]:
        return Fraction(0), Fraction(0)
    if y > values[-1]:
        return Fraction(1), Fraction(1)

    def after(i):
        return levels[i] + (levels[i + 1] - levels[i]) * (y - values[i]) / (values[i + 1] - values[i])

    below, upto = bisect_left(values, y) - 1, bisect_right(values, y) - 1
    return Fraction(0) if below < 0 else after(below), Fraction(1) if y == values[-1] else after(upto)


def losses(forecast, baseline):
    """{outcome: the forecast's CRPS minus the baseline's} at every outcome where that difference can turn.

    A CRPS changes with the outcome at the rate 2F - 1, so the difference changes at twice the difference of the two
    distribution functions and turns only where they cross. Between neighbouring quantiles both are straight lines.
    Outside all quantiles the difference stays constant.
    """
    forecast, baseline = exact(forecast), exact(baseline)
    points = sorted({*forecast[1], *baseline[1]})
    gap = crps(*forecast, points[0]) - crps(*baseline, points[0])
    out = {points[0]: gap}
    for a, b in zip(points, points[1:]):
        start = limits(*forecast, a)[1] - limits(*baseline, a)[1]
        end = limits(*forecast, b)[0] - limits(*baseline, b)[0]
        if start * end < 0:
            cross = a + (b - a) * start / (start - end)
            out[cross] = gap + start * (cross - a)
        gap += (start + end) * (b - a)
        out[b] = gap
    return out


def most_lost(forecast, baseline):
    """W: the largest value, over all outcomes, of the forecast's CRPS minus the baseline's."""
    return max(losses(forecast, baseline).values())


def score(forecast, baseline, outcome, scale=None):
    """x of one question, rounded down to twelve decimals, which can only make the claim harder."""
    scale = most_lost(forecast, baseline) if scale is None else scale
    if scale <= 0:
        return Fraction(0)  # Only the same distribution twice never loses: there is nothing to win either.
    x = (crps(*baseline, outcome) - crps(*forecast, outcome)) / scale
    x = (x / STEP).__floor__() * STEP
    if x < -1:
        raise AssertionError("a question lost more than the most it could lose")
    return x


def round_score(scores):
    return sum(scores, Fraction(0)) / len(scores)


def wealth(rounds):
    """One account after its rounds so far, in order."""
    total = Fraction(0)
    for stake in STAKES:
        product = Fraction(1)
        for x in rounds:
            product *= 1 + stake * x
        total += product
    return total / len(STAKES)


def accounts(rounds):
    """{number: wealths after each of its rounds}. rounds: [(number of the week since the first that counts, score)]."""
    out = {}
    for number in range(ACCOUNTS):
        own = [x for week, x in sorted(rounds) if week % ACCOUNTS == number]
        out[number] = [wealth(own[:n]) for n in range(1, len(own) + 1)]
    return out


def claimed(rounds):
    """Once an account has reached the bound, the claim stands, whatever comes later."""
    return any(value >= REACH for path in accounts(rounds).values() for value in path)


def document(written_utc, first_week, cohort, calendar):
    """The rule as it is stamped by both timestamp authorities before the first round that counts."""
    return {
        "schema": "forl.forecast.standing-claim.v1", "imprint_alg": "sha256", "ledger": "forecasts/wk0",
        "bead": "RC-07", "written_utc": written_utc, "author": {"kind": "Agent", "id": "forl-lead"},
        "first_target_week": first_week, "target_weeks": "every Friday from the first, without an end date",
        "cohort": cohort, "calendar": calendar,
        "only_rule": "the first rule of this ledger is the only one: a second one is refused once a weekly round exists, and a "
                     "round older than the rule stops the account",
        "round": f"The one that FORL's own program makes from the cohort for the target week, and nothing else. Its input ends "
                 f"{LEAD_WEEKS} weeks before the target, and both timestamps prove that it was registered before the target week "
                 "began (lead class Forecast). The model behind it may change between rounds, never within one.",
        "replay": "no claim stands before every forecast and every baseline that counts has been computed again from the "
                  "archived input and found the same",
        "score_of_a_question": "x = (CRPS of the baseline - CRPS of the forecast) / W, W = the largest value of CRPS of the "
                               "forecast - CRPS of the baseline over all outcomes; rounded down to 12 decimals; 0 when both "
                               "distributions are the same",
        "score_of_a_round": "sum of x over all questions of the round's template / their number; a question that was not "
                            "registered counts -1",
        "outcome": "the reported week of EIA's first release for the target week, as this archive recorded it",
        "never_dropped": f"a round enters its account when all its outcomes are recorded, or else {RECORDED_WITHIN} days after the "
                         "end of its target week; from then on a question counts -1 until its outcome is recorded and its "
                         "forecast and both companions are admitted with the lead class Forecast",
        "missed_week": "a week without such a round counts -1 from its begin on, the worst score there is, so that leaving a "
                       "round out never helps",
        "limit": "nothing here shows whether somebody keeps a second ledger and publishes the better one; only the public commits, "
                 "made before the numbers are out, speak against that",
        "stakes": [str(s) for s in STAKES], "accounts": ACCOUNTS,
        "account_of_a_round": "number of weeks since the first target week, modulo the number of accounts",
        "wealth": "average over the stakes of the products of (1 + stake * score of a round)",
        "level": str(LEVEL), "claim_when_an_account_reaches": str(REACH),
        "baselines": {name: "a claim of its own, with its own accounts and its own 5%" for name in BASELINES},
        "both_are_reported": "FORL beats both only when both claims stand; neither is shown without the other",
        "claim_means": "in at least one round the forecast was expected to beat the baseline; not by how much, nor on average",
        "not_pooled": "round 1 does not count, its outcomes were public before this rule; CER and RIN rounds never enter",
    }
