"""plant_rule.py ROOT: plants faults in the planner that leaves oil on the ship, in the rule cast and in the card, one after another, and says
whether a test notices. ROOT is a clean clone at the commit to test. Every file is put back after each fault."""
import os
import pathlib
import signal
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
AT = "crates/forl-world/examples/provisional_"
PLANNER, MONEY, CASTS, CARD = (f"{AT}{name}.rs" for name in ("planner", "money", "casts", "card"))
FAULTS = [
    ("the plan may leave nothing", PLANNER, "maximum: Some(landing.clone().map(|(_, lot)| lot[0]).sum())", "maximum: Some(0 * landing.clone().map(|(_, lot)| lot[0]).sum::<i128>())"),
    ("the plan may leave more than comes", PLANNER, "maximum: Some(landing.clone().map(|(_, lot)| lot[0]).sum()), profit: least - 1", "maximum: None, profit: least - 1"),
    ("leaving counts more than the oil is worth", PLANNER, "profit: least - 1 }", "profit: least + 1 }"),
    ("leaving counts the highest price", PLANNER, ".map(|prices| prices[OIL]).min()", ".map(|prices| prices[OIL]).max()"),
    ("it expects more oil than the tank holds", PLANNER, "(after[OIL] + lot[0]).min(self.book.full[OIL])", "after[OIL] + lot[0]"),
    ("the account buys what was left behind", MONEY, "lot[OIL] - left", "lot[OIL]"),
    ("the rule never stops", CASTS, "is_some_and(|prices| pays(&prices))", "is_some()"),
    ("the rule forgets the hydrogen", CASTS, " + mode.hydrogen * prices[1]", ""),
    ("the rule sells half", CASTS, "vec![tank, 4]", "vec![tank, 2]"),
    ("the rule runs at half speed", CASTS, "pays(&prices)) { 2 * FULL_RATE }", "pays(&prices)) { FULL_RATE }"),
    ("the bar is somebody else", CARD, "let bar = self.against(Cast::Rule).adjusted;", "let bar = self.against(Cast::Scripted).adjusted;"),
]
TESTS = [word for name in ("rc_10_plan", "rc_10_gap", "rc_11_casts", "rc_11_card") for word in ("--test", name)]


def test():
    # Its own process group, so that a test that never ends can be stopped with everything it started.
    run = subprocess.Popen(["cargo", "test", "--locked", "-q", "-p", "forl-world", "--no-fail-fast", *TESTS], cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
    try:
        out = run.communicate(timeout=240)[0]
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
for name, path, old, new in FAULTS:
    file = root / path
    text = file.read_text()
    if text.count(old) != 1:
        print(f"{name}: THE TEXT IS THERE {text.count(old)} TIMES", flush=True)
        missed += 1
        continue
    try:
        file.write_text(text.replace(old, new))
        said = test()
    finally:
        file.write_text(text)
    missed += not said.startswith("noticed")
    print(f"{name}: {said or 'NOT NOTICED'}", flush=True)
print(f"faults: {len(FAULTS)}, not noticed or not planted: {missed}")
