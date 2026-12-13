"""Descriptive diagnostics for the WK0 linear quantile completion with endpoint atoms."""
import hashlib
import re
from bisect import bisect_left, bisect_right
from fractions import Fraction

import forl_forecast as ff

COVERAGES = (50, 80, 95)


def quantile(levels, values, p):
    """The registered completion holds each endpoint constant through its tail."""
    i = bisect_left(levels, p)
    if i == 0:
        return values[0]
    if i == len(levels):
        return values[-1]
    weight = (p - levels[i - 1]) / (levels[i] - levels[i - 1])
    return values[i - 1] + weight * (values[i] - values[i - 1])


def pit_bounds(levels, values, y):
    """Return F(y-) and F(y), retaining endpoint and interior atoms."""
    left = bisect_left(values, y)
    right = bisect_right(values, y)
    if left < right:
        return (levels[left] if left else Fraction(0),
                levels[right - 1] if right < len(values) else Fraction(1))
    if left == 0 or left == len(values):
        p = Fraction(int(left != 0))
    else:
        weight = (y - values[left - 1]) / (values[left] - values[left - 1])
        p = levels[left - 1] + weight * (levels[left] - levels[left - 1])
    return p, p


def diagnostics(levels, values, y, question):
    """Compute diagnostics for the validated distribution and its frozen question.

    Optional pit_seed is 32 bytes encoded as lower-case hex. Every entrant for
    this question uses the same draw. An older question has no retroactive seed.
    """
    intervals = {}
    for pct in COVERAGES:
        tail = Fraction(100 - pct, 200)
        intervals[str(pct)] = quantile(levels, values, tail) <= y <= quantile(levels, values, 1 - tail)
    lo, hi = pit_bounds(levels, values, y)
    seed = question.get("pit_seed")
    if "pit_seed" in question and not (isinstance(seed, str) and re.fullmatch("[0-9a-f]{64}", seed)):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="pit_seed must encode 32 bytes in lower-case hex")
    if lo == hi:
        pit = lo
    elif seed is None:
        pit = None
    else:
        key = b"forl.forecast.wk0.pit.v1\x00" + bytes.fromhex(seed) + question["qid"].encode("utf-8")
        bits = int.from_bytes(hashlib.sha256(key).digest(), "big")
        pit = lo + (hi - lo) * Fraction(2 * bits + 1, 2 ** 257)
    return intervals, lo, hi, pit


def summarize(rows):
    """Each unique admitted author fill contributes once, independent of its baseline count."""
    strata = {}
    for row in rows:
        if row["status"] in ("DescriptiveFirstObserved", "DescriptiveFirstRelease"):
            key = (row["author"]["kind"], row["author"]["id"], row["family"], row["lead"],
                   row["horizon_months" if row["family"] in ("F4", "F6") else "horizon_weeks"], row["unit"], row["score_version"], row.get("outcome_basis", "FirstObserved"))
            strata.setdefault(key, {}).setdefault(row["question"], []).append(row)
    curves = []
    for (kind, author, family, lead, horizon, unit, version, outcome_basis), questions in sorted(strata.items()):
        unique = [records[0] for records in questions.values() if len(records) == 1]
        cover = {str(pct): sum(row["central_interval_contains"][str(pct)] for row in unique) for pct in COVERAGES}
        bins = [0] * 10
        for row in unique:
            bucket = row["pit"]["decile"]
            if bucket is not None:
                bins[bucket] += 1
        curves.append({"author": {"kind": kind, "id": author}, "family": family, "lead": lead,
                       ("horizon_months" if family in ("F4", "F6") else "horizon_weeks"): horizon, "unit": unit, "score_version": version, "outcome_basis": outcome_basis,
                       "unique_author_fills": len(unique), "central_interval_hits_by_percent": cover,
                       "ambiguous_questions": sorted(q for q, records in questions.items() if len(records) > 1),
                       "pit_histogram": {"deciles": bins, "n": sum(bins), "missing_seed": len(unique) - sum(bins)}})
    return curves
