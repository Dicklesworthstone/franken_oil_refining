"""breaker.py: a month whose ships come every day, and a list of worths that proves too low a bound for it if nobody looks at how close together the ships come.

The draft of check_month.py did not look. Here its two lines that refuse such a month are taken out again, to show what they are for."""
import inspect
import pathlib
import random
import sys

sys.path.insert(0, sys.argv[1] if len(sys.argv) > 1 else str(pathlib.Path(__file__).resolve().parents[2] / "scripts/verify"))
import check_month
import test_check_month as made_up

source = inspect.getsource(check_month.bound)
lines = source.splitlines()
at = next(number for number, line in enumerate(lines) if "sent - crude * hour >" in line)
assert "raise ValueError" in lines[at + 1]
names = dict(vars(check_month))
exec("\n".join(lines[:at] + lines[at + 2:]), names)

guarded, check_month.bound = check_month.bound, names["bound"]
dice = random.Random(5)
month = made_up.month(dice, 30)
month["ships"] = [[24 * day + 1, 120] for day in range(30)]
usual = [tank["usual"] for tank in month["tanks"]]
month["worths"] = [[0, *usual[1:], 60_000] for _ in range(60)]
wrong, money = made_up.play(month, dice, eager=True)
print("rules that the player broke:", len(wrong))
print("earned", money // 10**21, "cents; without the look at the ships 'nobody can pass'", names["bound"](month) // 10**21, "cents")
try:
    guarded(month)
    print("NOT REFUSED")
except ValueError as why:
    print("refused:", why)
