#!/usr/bin/env python3
"""BD-018: the human-budget schema check and the audit-load sizing (§72.2 rule 3), standalone at WK0.

Subcommands:
  check   the schema check over registries/human_budget.toml: accepts the declared rates; rejects negative, missing or
          undeclared ([U] in place of a number) values, a missing role, a unit or source or label missing, and an
          inconsistent approver triple (cards_per_day_cap must equal floor(minutes_per_day / minutes_per_card), with
          minutes_per_card > 0). Exit 0 accepted, 1 rejected.
  size    runs the check first (a rejected registry is never sized against), then sizes G-WAR-04's salt calendar and
          G-SG-01's two audit arms against the quotas, in matching units, and writes the sizing receipt. Exit 0 all fit,
          1 rejected, 3 a demand exceeds its quota (naming consumer, arm and both figures).

Stdlib only (Python 3.11+); BLAKE3 by the `b3sum` CLI. BD-032 (`forl-registry`) later parses the same bytes. Roles
only; no personal names. No gate is decided here: G-WF-04 (BD-309), G-WAR-04 (BD-233) and G-SG-01 (BD-202) consume
the budget; `forl doctor`'s card-rate check is BD-101's.
"""
import argparse
import datetime as dt
import json
import math
import os
import subprocess
import sys
import tomllib
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
REGISTRY = os.path.join(REPO, "registries", "human_budget.toml")
ROLES = ("approver", "reviewer", "key_ceremony", "sponsor")
LABELS = {"FACT", "DERIVED", "TARGET", "[U]"}
PLAN_LABELS = {"FACT", "DERIVED"}  # only the approver line has a plan number
APPROVER_FIELDS = ("minutes_per_day", "minutes_per_card", "cards_per_day_cap")


def is_num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def now_utc():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def b3(path):
    return subprocess.run(["b3sum", "--no-names", path], capture_output=True, text=True, check=True).stdout.strip()


def check_data(d):
    """Returns the list of rejections: {role, field, rule, detail}."""
    rej = []

    def bad(role, field, rule, detail):
        rej.append({"role": role, "field": field, "rule": rule, "detail": detail})

    rows = d.get("role", [])
    seen = {}
    for r in rows:
        name = r.get("role", "?")
        seen[name] = seen.get(name, 0) + 1
        if name not in ROLES:
            bad(name, "role", "role_unknown", f"{name!r} is not one of {list(ROLES)}")
    for name in ROLES:
        if name not in seen:
            bad(name, "role", "role_missing", f"no [[role]] row for {name}")
    for name, c in seen.items():
        if c > 1:
            bad(name, "role", "role_duplicated", f"{c} rows for {name}")
    for r in rows:
        name = r.get("role", "?")
        q = r.get("quota")
        if "quota" not in r:
            bad(name, "quota", "quota_missing", "the row has no quota; no default is filled in")
        elif isinstance(q, str):
            bad(name, "quota", "quota_undeclared", f"quota is {q!r}, not a number: an undeclared [U] value fails before sizing")
        elif not is_num(q):
            bad(name, "quota", "quota_not_a_number", f"quota {q!r}")
        elif q < 0 or (isinstance(q, float) and not math.isfinite(q)):
            bad(name, "quota", "quota_negative", f"quota {q} for role {name} is negative")
        if not (r.get("unit") or "").strip():
            bad(name, "unit", "unit_missing", "the quota has no unit")
        if not (r.get("source") or "").strip():
            bad(name, "source", "source_missing", "the quota has no source")
        lab = r.get("label")
        if lab not in LABELS:
            bad(name, "label", "label_invalid", f"label {lab!r} is not one of {sorted(LABELS)}")
        elif name != "approver" and lab in PLAN_LABELS:
            bad(name, "label", "label_claims_plan_value",
                f"the plan gives no {name} number; the label must be TARGET or [U], not {lab}")

    a = d.get("approver")
    if not isinstance(a, dict):
        bad("approver", "approver", "approver_line_missing", "no [approver] table")
    else:
        miss = [f for f in APPROVER_FIELDS if f not in a]
        for f in miss:
            bad("approver", f, "approver_field_missing", f"{f} is not declared")
        if not miss:
            B, t, n = a["minutes_per_day"], a["minutes_per_card"], a["cards_per_day_cap"]
            if not all(isinstance(x, int) and not isinstance(x, bool) for x in (B, t, n)):
                bad("approver", "approver", "approver_not_integer", f"{B!r}/{t!r}/{n!r} must be integers")
            elif B < 0 or n < 0:
                bad("approver", "approver", "quota_negative", f"approver minutes_per_day {B} or cap {n} is negative")
            elif t <= 0:
                bad("approver", "minutes_per_card", "approver_zero_minutes_per_card",
                    f"minutes_per_card = {t}: the approver line cannot be evaluated (no division)")
            elif n != B // t:
                bad("approver", "cards_per_day_cap", "approver_inconsistent",
                    f"cap {n} != floor({B} / {t}) = {B // t}")
            for r in rows:
                if r.get("role") == "approver" and is_num(r.get("quota")) and isinstance(B, int) and r["quota"] != B:
                    bad("approver", "quota", "approver_quota_mismatch",
                        f"role quota {r['quota']} != minutes_per_day {B}")
    return rej


def load(path):
    with open(path, "rb") as fh:
        return tomllib.load(fh)


def size_data(d):
    """Sizes the consumers. Returns (receipt_rows, rejections). Call only on a schema-clean registry."""
    rej, out = [], []
    a = d["approver"]
    quotas = {r["role"]: r for r in d["role"]}
    dem = d.get("demand", [])

    def bad(consumer, arm, rule, detail):
        rej.append({"consumer": consumer, "arm": arm, "rule": rule, "detail": detail})

    consumers = {x.get("consumer") for x in dem}
    for need in ("G-WAR-04", "G-SG-01"):
        if need not in consumers:
            bad(need, None, "sizing_consumer_missing", f"no [[demand]] row for {need}")
    arms = sorted(x.get("arm") for x in dem if x.get("consumer") == "G-SG-01")
    if "G-SG-01" in consumers and arms != ["gym", "surface"]:
        bad("G-SG-01", None, "sizing_arms_wrong", f"G-SG-01 arms must be gym and surface, found {arms}")

    for x in dem:
        c, arm, role = x.get("consumer"), x.get("arm"), x.get("role")
        qrow = quotas.get(role)
        if qrow is None:
            bad(c, arm, "sizing_role_unknown", f"demand names role {role!r}")
            continue
        base = {"consumer": c, "arm": arm, "role": role, "quota_label": qrow["label"], "demand_label": x.get("label"),
                "owner_confirmed": bool(qrow.get("owner_confirmed", False)) and bool(x.get("owner_confirmed", True))}
        if c == "G-WAR-04":
            if qrow["unit"] != "min/approver-day":
                bad(c, arm, "sizing_unit_unconvertible",
                    f"demand is cards/day x minutes per card (min/approver-day); quota unit is {qrow['unit']}")
                continue
            try:
                S, f, k, lam = x["salts"], Fraction(str(x["salt_fraction"])), x["approvers"], x["lambda_class"]
            except KeyError as e:
                bad(c, arm, "sizing_input_undeclared", f"{e.args[0]} is not declared")
                continue
            cap, t = a["cards_per_day_cap"], a["minutes_per_card"]
            served = x.get("planned_cards_per_day", min(cap, lam))
            minutes = served * t
            days = None
            if served > 0 and f > 0 and k > 0:
                days = math.ceil(Fraction(S) / (Fraction(min(cap, lam)) * f * k))
            row = dict(base, salts=S, salt_fraction=float(f), approvers=k, lambda_class=lam, served_cards_per_day=served,
                       demand=minutes, quota=qrow["quota"], unit="min/approver-day", salt_calendar_approver_days=days,
                       fits=minutes <= qrow["quota"] * k)
            if not row["fits"]:
                bad(c, arm, "sizing_demand_exceeds_quota",
                    f"G-WAR-04 needs {minutes} min/approver-day ({served} cards x {t} min) against a quota of "
                    f"{qrow['quota']} x {k} approver(s)")
            out.append(row)
        elif c == "G-SG-01":
            if "audit_minutes_per_task" not in x or not is_num(x["audit_minutes_per_task"]):
                bad(c, arm, "sizing_audit_rate_undeclared",
                    f"G-SG-01 arm {arm}: audit_minutes_per_task is undeclared ([U]); no default is used")
                continue
            if x["audit_minutes_per_task"] < 0:
                bad(c, arm, "sizing_audit_rate_negative", f"G-SG-01 arm {arm}: {x['audit_minutes_per_task']}")
                continue
            if qrow["unit"] != "h/week" or not is_num(x.get("window_weeks")) or x.get("window_weeks", 0) <= 0:
                bad(c, arm, "sizing_unit_unconvertible",
                    f"G-SG-01 arm {arm}: demand is minutes over a declared window in weeks (h/week); quota unit is "
                    f"{qrow['unit']} and window_weeks is {x.get('window_weeks')!r}; no conversion is declared")
                continue
            hours = Fraction(str(x["tasks"])) * Fraction(str(x["audit_minutes_per_task"])) / 60
            per_week = hours / Fraction(str(x["window_weeks"]))
            row = dict(base, tasks=x["tasks"], audit_minutes_per_task=x["audit_minutes_per_task"],
                       window_weeks=x["window_weeks"], demand=float(per_week), quota=qrow["quota"], unit="h/week",
                       total_hours=float(hours), fits=per_week <= Fraction(str(qrow["quota"])))
            if not row["fits"]:
                bad(c, arm, "sizing_demand_exceeds_quota",
                    f"G-SG-01 arm {arm} needs {float(per_week):g} h/week ({x['tasks']} tasks x "
                    f"{x['audit_minutes_per_task']} min over {x['window_weeks']} week(s)) against a reviewer quota of "
                    f"{qrow['quota']} h/week")
            out.append(row)
        else:
            bad(c, arm, "sizing_consumer_unknown", f"{c!r} is not a sized consumer")
    return out, rej


def salt_calendar(S, f, k, lam, cap=20):
    """The §45.4 salt calendar in approver-days: S / (min(cap, lam) * f * k), rounded up."""
    return math.ceil(Fraction(S) / (Fraction(min(cap, lam)) * Fraction(str(f)) * k))


def n_max(minutes_per_day, minutes_per_card):
    if minutes_per_card <= 0:
        raise ValueError("minutes_per_card must be positive")
    return minutes_per_day // minutes_per_card


def log_line(path, act, role, digest, **kw):
    if not path:
        return
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(dict({"act": act, "role": role, "utc": now_utc(), "artefact_digest": "blake3:" + digest},
                                 **kw), sort_keys=True) + "\n")


def cmd_check(a):
    d = load(a.registry)
    rej = check_data(d)
    out = {"verdict": "rejected" if rej else "accepted", "registry": os.path.relpath(a.registry, REPO)
           if a.registry.startswith(REPO) else os.path.basename(a.registry), "rejections": rej,
           "roles": sorted(r.get("role", "?") for r in d.get("role", []))}
    print(json.dumps(out, sort_keys=True))
    for r in rej:
        print(f"REJECT role={r['role']} {r['rule']}: {r['detail']}", file=sys.stderr)
    log_line(a.log, "budget_checked", "delivery lead", b3(a.registry), case=a.case or "registry",
             verdict=out["verdict"], reason=[r["rule"] for r in rej])
    return 1 if rej else 0


def cmd_size(a):
    d = load(a.registry)
    rej = check_data(d)
    if rej:
        print(json.dumps({"verdict": "rejected", "stage": "schema", "rejections": rej}, sort_keys=True))
        for r in rej:
            print(f"REJECT role={r['role']} {r['rule']}: {r['detail']}", file=sys.stderr)
        return 1
    rows, srej = size_data(d)
    digest = b3(a.registry)
    receipt = {"bead": "BD-018", "registry_blake3": digest, "generated_utc": now_utc(),
               "note": "sizes the declared demands against the quotas; decides no gate. Rows with owner_confirmed=false "
                       "rest on [U] values pending the budget owner or gate owner",
               "approver_line": {"minutes_per_day": d["approver"]["minutes_per_day"],
                                 "minutes_per_card": d["approver"]["minutes_per_card"],
                                 "n_max": n_max(d["approver"]["minutes_per_day"], d["approver"]["minutes_per_card"])},
               "salt_calendar_approver_days": {"S=300,f=0.10,k=1,lambda=20": salt_calendar(300, 0.10, 1, 20),
                                               "S=300,f=0.05,k=1,lambda=20": salt_calendar(300, 0.05, 1, 20),
                                               "S=300,f=0.10,k=1,lambda=4": salt_calendar(300, 0.10, 1, 4)},
               "low_volume_flag": "a class with lambda_class below the cap stretches the calendar (750 days at lambda "
                                  "= 4); the class is flagged when its queue opens (§45.4); no shortcut is taken",
               "consumers": rows, "rejections": srej}
    if a.out:
        with open(a.out, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"verdict": "rejected" if srej else "fits", "consumers": len(rows), "rejections": srej},
                     sort_keys=True))
    for r in srej:
        print(f"REJECT consumer={r['consumer']} arm={r['arm']} {r['rule']}: {r['detail']}", file=sys.stderr)
    log_line(a.log, "sizing_recorded", "delivery lead", b3(a.out) if a.out else digest, registry_blake3=digest,
             verdict="rejected" if srej else "fits", reason=[r["rule"] for r in srej])
    return 3 if srej else 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="cmd", required=True)
    for name, fn in (("check", cmd_check), ("size", cmd_size)):
        s = sub.add_parser(name)
        s.add_argument("--registry", default=REGISTRY)
        s.add_argument("--log")
        s.add_argument("--case")
        if name == "size":
            s.add_argument("--out")
        s.set_defaults(fn=fn)
    a = p.parse_args(argv)
    return a.fn(a)


if __name__ == "__main__":
    sys.exit(main())
