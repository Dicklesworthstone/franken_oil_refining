"""What bd_060_clock_order.sh has to find in the output of the programs that it ran. Exit 0 if it is there."""
import json
import re
import sys


def records(path):
    with open(path, encoding="utf-8") as lines:
        return [json.loads(line) for line in lines if line.startswith("{")]


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_060: {said}")


def loaded(path):
    seen = {r.get("registry"): r for r in records(path) if r.get("kind") == "registry"}
    for name in ("calendars", "priority"):
        demand(name in seen, f"no record of {name}")
        demand(seen[name].get("verdict") == "loaded", f"{name}: {seen[name]}")


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def orders(path, what):
    return [r for r in records(path) if r["what"] == what]


# §25.4, premise 7, by the numbers of the classes: the order expires (1), the result is released (5), the standing
# orders run (7), two seats wake (8) and move (9), Hse before the planner.
SIX_O_CLOCK = ['1 ExpiresOrder7', '5 ReleasesRon { tenths: 913 }', '7 RunsStandingOrders', '8 Wakes("Hse")',
               '8 Wakes("Planner")', '9 Moves("Hse")', '9 Moves("Planner")']


def morning(path):
    rows = orders(path, "premise7")
    # At 06:00 under the shipped order and under the control's; one nanosecond later under the shipped one.
    shipped = {r["priority"] for r in orders(path, "workers")}
    demand(len(shipped) == 1, f"the threads ran under {len(shipped)} orders")
    ours = {r["case"]: r["log"] for r in rows if r["priority"] in shipped}
    other = [r for r in rows if r["priority"] not in shipped]
    demand(sorted(ours) == [0, 1], f"mornings under the shipped order: {sorted(ours)}")
    demand(ours[0] == SIX_O_CLOCK, f"06:00 went {ours[0]}")
    later = [line for line in SIX_O_CLOCK if not line.startswith("5")]
    demand(ours[1] == later, f"with the release a nanosecond later, 06:00 went {ours[1]}")
    demand(len(other) == 1 and sorted(other[0]["log"]) == sorted(SIX_O_CLOCK) and other[0]["log"] != SIX_O_CLOCK,
           f"the control's order made no difference: {other}")


def refusals(path):
    seen = {(r["code"], r["subcase"], r["exit"], r["raised_by"], r["fix"]) for r in records(path)}
    for wanted in [
        (944, "", 3, "forl-clock", "declare_precedence"),
        (109, "non_integral_period", 3, "forl-types", "declare_integral_period"),
        (109, "sim_time_overflow", 3, "forl-types", "narrow_domain"),
        (109, "", 3, "forl-clock", "none"),
        (506, "", 5, "forl-clock", "supply_input"),
    ]:
        demand(wanted in seen, f"no refusal {wanted}")


def workers(path):
    rows = orders(path, "workers")
    demand(sorted({r["case"] for r in rows}) == [1, 2, 4, 8], f"threads: {rows}")
    demand(len({r["sequence"] for r in rows}) == 1, "the threads gave more than one order")


def needs():
    packages = {p["name"]: p for p in json.load(sys.stdin)["packages"]}
    wanted = [d for d in packages["forl-clock"]["dependencies"] if d["kind"] != "dev"]
    names = sorted(d["name"] for d in wanted)
    print(json.dumps({"crate": "forl-clock", "needs": names}))
    demand(names and set(names) <= {"forl-types", "forl-runtime"}, f"forl-clock needs {names}")


def shorten(source, target):
    """The site's day loses an hour, as it does when the clocks go forward."""
    with open(source, encoding="utf-8") as text:
        before, mark, after = text.read().partition('id = "site-local:')
    demand(mark and "day_s = 86400" in after, "no such row")
    with open(target, "w", encoding="utf-8") as out:
        out.write(before + mark + after.replace("day_s = 86400", "day_s = 82800", 1))


def rejected(path):
    rows = [r for r in records(path) if r.get("verdict") == "rejected"]
    demand(len(rows) == 1, f"{len(rows)} rejections")
    row, refusal = rows[0], rows[0].get("refusal") or {}
    got = (row.get("registry"), row.get("lint_id"), refusal.get("code"), refusal.get("subcase"), refusal.get("exit"))
    want = ("calendars", "calendars/dst-dependent-day", 902, "registry_load_rejected", 5)
    demand(got == want, f"got {got}, want {want}")
    demand(str(row.get("row", "")).startswith("site-local:"), f"the row is {row.get('row')}")
    demand(refusal.get("raised_by") == "forl-registry", f"raised by {refusal.get('raised_by')}")


if __name__ == "__main__":
    {f.__name__: f for f in (loaded, ran, morning, refusals, workers, needs, shorten, rejected)}[sys.argv[1]](*sys.argv[2:])
