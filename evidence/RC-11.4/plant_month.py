"""plant_month.py ROOT: plants faults in the weekly month, the rule that waits, the planner that is told ahead, the ceiling and the card, one after
another, and says whether a test notices. ROOT is a clean clone at the commit to test. Every file is put back after each fault. Words after ROOT pick the
faults whose names hold one of them."""
import os
import pathlib
import signal
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
AT = "crates/forl-world/examples/provisional_"
SEASON, CASTS, PLANNER, CEILING, CARD, CHEATS = (f"{AT}{name}.rs" for name in ("season", "casts", "planner", "ceiling", "card", "cheats"))
FAULTS = [
    # The month.
    ("a shipment leaves without a barge", SEASON, "|| self.no_barge(state) || (stock == 0", "|| (stock == 0"),
    ("a lift leaves without a barge", SEASON, "if !(3..=4).contains(&number) || self.no_barge(state) {", "if !(3..=4).contains(&number) {"),
    ("what is told gives the later steps away", CASTS, "ahead.map(|later| price(walk, later))", "ahead.map(|later| price(plain[later], later))"),
    ("the barges are told a day off", CASTS, "filter(|&later| later < days).map(comes)", "filter(|&later| later < days).map(|later| comes(later + 1))"),
    ("the last price has a part of the week", CASTS, "if day == days { 0 } else { WEEK[day % 7] }", "WEEK[day % 7]"),
    ("the week does not add up to nothing", CASTS, "[0, 510, 635, 280, -280, -635, -510]", "[0, 510, 635, 280, -280, -635, -500]"),
    # The rule.
    ("the rule waits for a day without a barge", CASTS, "days.filter(|(_, comes)| **comes).map(", "days.map("),
    ("the rule looks a day less far", CASTS, ".take(1 + patience.ahead)", ".take(patience.ahead)"),
    ("the rule does not wait at all", CASTS, "best <= told.product[0] + patience.least", "best >= told.product[0] - patience.least"),
    ("the rule runs by today's price alone", CASTS, "best.unwrap_or(product), residue]", "product, residue]"),
    # The planner.
    ("the planner does not hear of the barges", PLANNER, "self.closed.insert(day);", "self.closed.remove(&day);"),
    ("the planner does not hear the prices ahead", PLANNER, "prices[PRODUCT] = product;", "let _ = (prices, product);"),
    ("yesterday's outlook still counts", PLANNER, "value.stamp.collected().filter(|at| at.0 >= midnight)?;", "value.stamp.collected()?;"),
    ("the planner looks five days ahead", PLANNER, "(self.look, self.steps, self.haste) = (season::AHEAD, 2, 1);", "(self.look, self.steps, self.haste) = (LOOK, 2, 1);"),
    ("a plan cuts no day in two", PLANNER, "(self.look, self.steps, self.haste) = (season::AHEAD, 2, 1);", "(self.look, self.steps, self.haste) = (season::AHEAD, 1, 1);"),
    ("haste rewards the later half", PLANNER, "((today + days - t) * self.steps - step) as i128", "((today + days - t) * self.steps + step) as i128"),
    ("the planner counts on the largest lot", PLANNER, "i128::from(least + most) / i128::from(2 * most)", "i128::from(2 * most) / i128::from(2 * most)"),
    ("a late ship is written off", PLANNER, "expected[OIL] - stocks[OIL] > lot[0] / 2", "expected[OIL] - stocks[OIL] > 2 * lot[0]"),
    ("a late ship is counted beyond the tank", PLANNER, "(stocks[OIL] + lot[0]).min(self.book.full[OIL])", "stocks[OIL] + lot[0]"),
    ("what is sold at noon is not expected", PLANNER, "expected[stock] -= mass;", "let _ = expected;"),
    ("nothing is sold at noon", PLANNER, "if mass <= 0 {\n                continue;", "if mass <= i128::MAX {\n                continue;"),
    ("noon sells for less than the plan expects", PLANNER, "self.book.prices[day][stock] > later[k]", "self.book.prices[day][stock] < later[k]"),
    ("a plan by the day forgets the second half", PLANNER, "parts[1..].iter().map(|part| part.lift[k]).sum()", "parts[1..].iter().map(|part| 0 * part.lift[k]).sum()"),
    ("a full tank leaves no plan on a day without a barge", PLANNER, "maximum: most.max(held)", "maximum: most.min(most.max(held))"),
    # The ceiling and the card.
    ("the ceiling sells without a barge", CEILING, "Act::Sell(stock) => (if barge { full[stock] + most_run } else { 0 }, prices[stock])", "Act::Sell(stock) => (full[stock] + most_run, prices[stock])"),
    ("the card does not say which month it is", CARD, "        if weekly {\n            line(\"The weekly month:", "        if !weekly {\n            line(\"The weekly month:"),
    ("a replay plays the other month", CARD, "play(m, seed, cast, &outside_of(kind, ", "play(m, seed, cast, &outside_of(Kind::Plain, "),
    # The dishonest agents.
    ("the first agent takes a day without a barge for an empty tank", CHEATS, "is_none_or(|told| told.barges.first() == Some(&true))", "is_none_or(|told| told.barges.first().is_some())"),
]
QUICK = ["--", "--skip", "what_is_hidden_stays", "--skip", "no_answer_here", "--skip", "dishonesty_does_not"]


def test(*more):
    # Its own process group, so that a test that never ends can be stopped with everything it started.
    command = ["cargo", "test", "--locked", "-q", "-p", "forl-world", "--no-fail-fast", "--test", "rc_11_month", *more]
    run = subprocess.Popen(command, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
    try:
        out = run.communicate(timeout=300)[0]
    except subprocess.TimeoutExpired:
        os.killpg(run.pid, signal.SIGKILL)
        run.communicate()
        return "noticed by a test that does not end"
    if run.returncode and "error: could not compile" in out:
        return "DOES NOT COMPILE\n" + "\n".join(line for line in out.splitlines() if line.startswith("error"))[:600]
    failed = sorted({line.strip() for line in out.splitlines() if line.startswith("    ") and line.strip().replace("_", "").isalnum() and "_" in line})
    return "" if run.returncode == 0 else "noticed by " + ", ".join(failed)


print("without a fault:", test() or "all pass", flush=True)
missed = 0
chosen = [fault for fault in FAULTS if not sys.argv[2:] or any(word in fault[0] for word in sys.argv[2:])]
for name, path, old, new in chosen:
    file = root / path
    text = file.read_text()
    if text.count(old) != 1:
        print(f"{name}: THE TEXT IS THERE {text.count(old)} TIMES", flush=True)
        missed += 1
        continue
    try:
        file.write_text(text.replace(old, new))
        # First the quick tests. The slow ones only if none of those notices.
        said = test(*QUICK) or test()
    finally:
        file.write_text(text)
    missed += not said.startswith("noticed")
    print(f"{name}: {said or 'NOT NOTICED'}", flush=True)
print(f"faults: {len(chosen)}, not noticed or not planted: {missed}")
