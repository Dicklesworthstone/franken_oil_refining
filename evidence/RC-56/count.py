"""count.py: what the planner earns less in the same month when it looks less often, with its plan followed day by day or with standing orders in between (RC-56)."""
import json
import pathlib

# Student's factor for 99 degrees of freedom and 95%, as forl-world's own `student` gives it.
STUDENT_99 = 1.98421695


def spread(values):
    n = len(values)
    assert n == 100
    mean = sum(values) / n
    return mean, STUDENT_99 * (sum((v - mean) ** 2 for v in values) / (n - 1) / n) ** 0.5


def months(name, first):
    """The hundred months from `first` on, in their order."""
    lines = [json.loads(line) for line in pathlib.Path(name).read_text().splitlines()]
    assert [line["month"] for line in lines] == list(range(first, first + 100)), name
    return lines


def says(mean, off, more, less):
    return more if mean > off else less if mean < -off else "cannot tell"


def tell(what, name, first):
    """One hundred: each way to look beside a plan every morning in the same month. Returns the months."""
    hundred, managers = months(name, first), months(f"managers_{first}.jsonl", first)
    assert all(len(m[key]) == len(WAYS) for m in hundred for key in ("earned_usd", "looked", "unplanned", "refused"))
    assert all(m["earned_usd"][0] == own["plans ahead"] for m, own in zip(hundred, managers)), "the two commands do not agree on the planner"
    earned, worth = spread([m["earned_usd"][0] for m in hundred]), spread([own["plans ahead"] - own["usual"] for own in managers])
    print(f"{what}: months {first} to {first + 99}. Mornings without a plan {sum(sum(m['unplanned']) for m in hundred)}, refused moves {sum(sum(m['refused']) for m in hundred)}")
    print(f"  a plan every morning earns {earned[0]:,.0f} +- {earned[1]:,.0f}, and {worth[0]:,.0f} +- {worth[1]:,.0f} more than the usual manager")
    for k, way in enumerate(WAYS[1:], 1):
        less = [m["earned_usd"][0] - m["earned_usd"][k] for m in hundred]
        a, off = spread(less)
        plans = sum(m["looked"][k] for m in hundred) / 100
        print(f"  {way:24}{plans:>5.1f} plans a month  {a:>9,.0f} +- {off:>7,.0f} less  {a / worth[0]:>6.1%} of planning's worth  "
              f"less in {sum(v > 0 for v in less):>3}, more in {sum(v < 0 for v in less):>3}  {says(a, off, 'earns less', 'earns more')}")
    return hundred


WAYS = ["every morning", "3 days, its plan", "5 days, its plan", "7 days, its plan", "10 days, its plan",
        "3 days, orders", "5 days, orders", "7 days, orders", "10 days, orders", "15 days, orders", "30 days, orders"]
for what, name, first in (("the hundred that counts", "months.jsonl", 9101), ("the first hundred, by the planner with the fault", "first.jsonl", 9001)):
    hundred = tell(what, name, first)
    print("  orders beside the plan with the same sleep:")
    for k in range(1, 5):
        more = [m["earned_usd"][k + 4] - m["earned_usd"][k] for m in hundred]
        a, off = spread(more)
        print(f"  {WAYS[k].split(',')[0]:24}{a:>9,.0f} +- {off:>7,.0f} more  more in {sum(v > 0 for v in more):>3}, less in {sum(v < 0 for v in more):>3}  "
              f"{says(a, off, 'orders earn more', 'orders earn less')}")
    print()
