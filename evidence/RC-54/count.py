"""count.py: what each thing that was built earned more in the same month, and how much higher that month's ceiling is, in two declared hundreds (RC-54)."""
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
    lines = [json.loads(line) for line in pathlib.Path(name).read_text().splitlines()]
    assert [line["month"] for line in lines] == list(range(first, first + 100)), name
    return lines


SITES = ["nothing", "crude", "lpg", "gasoline", "kerosene", "diesel", "coker-naphtha", "heavy-oil", "coke", "all eight", "jetty", "all and jetty"]
for name, first in (("first.jsonl", 7001), ("second.jsonl", 7101)):
    all_months = months(name, first)
    earned, most = (spread([m[key][0] for m in all_months]) for key in ("earned_usd", "most_usd"))
    print(f"months {first} to {first + 99}, as the refinery is: earned {earned[0]:,.0f} +- {earned[1]:,.0f}, ceiling {most[0]:,.0f} +- {most[1]:,.0f}")
    assert all(m["earned_usd"][k] <= m["most_usd"][k] for m in all_months for k in range(len(SITES))), "a month above its ceiling"
    assert sum(sum(m["unplanned"]) for m in all_months) == 0
    sevens = 0
    for k, site in enumerate(SITES[1:], 1):
        more = [m["earned_usd"][k] - m["earned_usd"][0] for m in all_months]
        (a, off), (b, roof) = spread(more), spread([m["most_usd"][k] - m["most_usd"][0] for m in all_months])
        says = "earns more" if a > off else "earns less" if a < -off else "cannot tell"
        print(f"  {site:14}{a:>10,.0f} +- {off:>7,.0f}  more in {sum(v > 0 for v in more):>3}, less in {sum(v < 0 for v in more):>3}   ceiling {b:>10,.0f} +- {roof:>7,.0f}  {a / b:>4.0%}  {says}")
        sevens += a if k <= 8 else 0
    print(f"  the eight tanks one by one add up to {sevens:,.0f}")
