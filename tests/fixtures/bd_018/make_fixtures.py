#!/usr/bin/env python3
"""Regenerates the BD-018 fixtures from registries/human_budget.toml by exact text substitution. Refuses to overwrite."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = open(os.path.join(HERE, "..", "..", "..", "registries", "human_budget.toml"), encoding="utf-8").read()


def sub(*pairs):
    t = BASE
    for old, new in pairs:
        assert t.count(old) == 1, old
        t = t.replace(old, new)
    return t


SPONSOR = '''[[role]]
role = "sponsor"
unit = "h/week"
quota = 4
source = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"
label = "[U]"
owner_confirmed = false

'''
CASES = {
    "accept_zero_quota_sponsor.toml": sub(("role = \"sponsor\"\nunit = \"h/week\"\nquota = 4", "role = \"sponsor\"\nunit = \"h/week\"\nquota = 0")),
    "accept_remainder_121_6_20.toml": sub(("minutes_per_day = 120 ", "minutes_per_day = 121 "), ("quota = 120\n", "quota = 121\n")),
    "reject_remainder_121_6_21.toml": sub(("minutes_per_day = 120 ", "minutes_per_day = 121 "), ("quota = 120\n", "quota = 121\n"), ("cards_per_day_cap = 20 ", "cards_per_day_cap = 21 ")),
    "reject_approver_negative.toml": sub(("quota = 120\n", "quota = -120\n")),
    "reject_sponsor_missing.toml": sub((SPONSOR, "")),
    "reject_reviewer_no_unit.toml": sub(('role = "reviewer"\nunit = "h/week"\n', 'role = "reviewer"\n')),
    "reject_reviewer_no_source.toml": sub(('quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"\n', "quota = 20\n")),
    "reject_triple_120_5_20.toml": sub(("minutes_per_card = 6 ", "minutes_per_card = 5 ")),
    "reject_zero_minutes_per_card.toml": sub(("minutes_per_card = 6 ", "minutes_per_card = 0 ")),
    "reject_undeclared_reviewer_hours.toml": sub(('role = "reviewer"\nunit = "h/week"\nquota = 20', 'role = "reviewer"\nunit = "h/week"\nquota = "[U]"')),
    "reject_key_ceremony_no_quota.toml": sub(('quota = 4\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12); BD-222 times ceremonies against it"\n', 'source = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12); BD-222 times ceremonies against it"\n')),
    "reject_label_missing.toml": sub(('quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"\nlabel = "[U]"\n', 'quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"\n')),
    "reject_reviewer_claims_fact.toml": sub(('quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"\nlabel = "[U]"', 'quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"\nlabel = "FACT"')),
    "size_reject_reviewer_below_one_arm.toml": sub(('quota = 20\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"', 'quota = 5\nsource = "no plan value; declared by the budget owner (P1 ruling S1 G01-Q12)"')),
    "size_reject_undeclared_audit_rate.toml": sub(("audit_minutes_per_task = 15\nwindow_weeks = 1\nlabel = \"[U]\"\nowner_confirmed = false\n\n[[demand]]", "window_weeks = 1\nlabel = \"[U]\"\nowner_confirmed = false\n\n[[demand]]")),
    "size_reject_unit_without_conversion.toml": sub(('arm = "surface"\nrole = "reviewer"', 'arm = "surface"\nrole = "key_ceremony"')),
    "size_reject_salts_beyond_cap.toml": sub(("lambda_class = 20\n", "lambda_class = 20\nplanned_cards_per_day = 25\n")),
}
for name, text in CASES.items():
    p = os.path.join(HERE, name)
    if os.path.exists(p):
        print("exists, kept:", name)
        continue
    open(p, "w", encoding="utf-8").write(text)
    print("wrote", name)
