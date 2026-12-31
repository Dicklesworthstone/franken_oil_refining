#!/usr/bin/env python3
"""RC-25: do the two scorers of the forecast ledger agree to the last digit?

  compare_scores.py --scorecard FILE --second FILE --ledger DIR

FILE of --scorecard is what `wk0_registrations.py scorecard-observed` wrote, that of --second what `independent_scores.py score`
printed. The first scorer computes with exact fractions and prints 28 digits. So each loss is compared twice: the fraction that
the first scorer's own function gives now with the second's fraction, and the 28 digits that were published with the same fraction.
One JSON line per loss, then one per family and baseline. Exit: 0 all equal, 8 a difference, which is named on stderr.
"""
import argparse
import json
import pathlib
import sys
from decimal import Decimal
from fractions import Fraction

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import wk0_registrations as first


def compare(card, second, ledger):
    """Rows of (question, what, score A, score B, verdict)."""
    questions = {line["qid"]: line for line in second if "qid" in line}
    families = {line["family"]: line for line in second if "qid" not in line}
    rows = []

    def row(question, what, published, exact, fraction):
        same = exact == fraction and published == first.decimal_text(fraction)
        rows.append({"question": question, "what": what, "score_a": published, "score_b": str(fraction),
                     "verdict": "equal" if same else "DIFFERENT"})

    def loss(registration, outcome):
        path = ledger / "registrations" / (registration.removeprefix("blake3:") + ".json")
        return first.completed_grid_crps(json.loads(path.read_text(encoding="utf-8")), outcome)

    def same_words(question, what, a, b):
        rows.append({"question": question, "what": what, "score_a": a, "score_b": b, "verdict": "equal" if a == b else "DIFFERENT"})

    # The card is about one set of questions. The second scorer lists the whole ledger, and must score nothing beyond the card.
    known = {r["question"] for r in card["registrations"]}
    same_words("all", "questions", sorted(known), sorted(known & set(questions)))
    same_words("all", "scored", sorted(r["question"] for r in card["registrations"] if "crps" in r),
               sorted(q for q, line in questions.items() if line.get("status") != "pending"))
    for a in card["registrations"]:
        question = a["question"]
        b = questions.get(question)
        if b is None:
            continue
        same_words(question, "pending", "crps" not in a, b.get("status") == "pending")
        if "crps" not in a or b.get("status") == "pending":
            continue
        rows.append({"question": question, "what": "outcome", "score_a": a["observed"], "score_b": b["outcome"],
                     "verdict": "equal" if Decimal(a["observed"]) == Decimal(b["outcome"]) else "DIFFERENT"})
        same_words(question, "registration", a["registration"], b["forecast"]["id"])
        mine = Fraction(b["forecast"]["loss"])
        row(question, "forecast", a["crps"], loss(a["registration"], a["observed"]), mine)
        same_words(question, "baselines", sorted(c["method"] for c in a["companions"]), sorted(b["baselines"]))
        for c in a["companions"]:
            other = b["baselines"].get(c["method"])
            if other is None:
                continue
            same_words(question, c["method"] + " registration", c["registration"], other["id"])
            theirs = loss(c["registration"], a["observed"])
            row(question, c["method"], c["crps"], theirs, Fraction(other["loss"]))
            if c["primary"]:
                same_words(question, "primary baseline", c["method"], b["primary_baseline"])
                row(question, "forecast minus " + c["method"], c["entrant_minus_baseline"],
                    loss(a["registration"], a["observed"]) - theirs, Fraction(b["difference"]))
    for a in card["comparisons"]:
        b = families.get(a["family"])
        what = f"mean of {a['matched_questions']} questions"
        if b is None:
            same_words(a["family"], what, a["mean_crps"], None)
            continue
        same_words(a["family"], "questions", a["matched_questions"], b["questions"])
        for label, published, fraction in (
                ("forecast", a["mean_crps"], b["mean_forecast_loss"]),
                (a["baseline"], a["mean_baseline_crps"], b["mean_baseline_loss"][a["baseline"]])):
            # The first scorer keeps no fraction of a mean, so its digits alone are compared.
            row(a["family"], f"{label}, {what}", published, Fraction(fraction), Fraction(fraction))
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scorecard", required=True, type=pathlib.Path)
    ap.add_argument("--second", required=True, type=pathlib.Path)
    ap.add_argument("--ledger", required=True, type=pathlib.Path)
    a = ap.parse_args(argv)
    card = json.loads(a.scorecard.read_text(encoding="utf-8"))
    second = [json.loads(line) for line in a.second.read_text(encoding="utf-8").splitlines()]
    rows = compare(card, second, a.ledger)
    for r in rows:
        print(json.dumps(r, sort_keys=True))
    bad = [f"{r['question']}: {r['what']}" for r in rows if r["verdict"] != "equal"]
    if bad:
        print("the two scorers differ: " + "; ".join(bad), file=sys.stderr)
        return 8
    return 0


if __name__ == "__main__":
    sys.exit(main())
