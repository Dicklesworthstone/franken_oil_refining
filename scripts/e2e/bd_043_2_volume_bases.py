"""What bd_043_2_volume_bases.sh has to find in the output of the test program. Exit 0 if it is there."""
import json
import re
import sys

# The case, its code and exit, and the words that its refusal has to hold: the law, and both bases or both stages.
WANTED = [
    ("two readings", 105, 3, ["INV-QTY-01", "Nsv", "Gsv"]),
    ("two readings", 105, 3, ["INV-QTY-01", "Std60F", "Std15C"]),
    ("a total", 105, 3, ["INV-QTY-01", "Nsv", "Gsv"]),
    ("tov-standard", 105, 3, ["INV-QTY-01", "TOV", "Standard(Std60F)"]),
    ("nsv-observed", 105, 3, ["INV-QTY-01", "NSV", "Observed"]),
    ("the step from GOV on GSV", 105, 3, ["INV-QTY-01", "GSV -> GSV"]),
    ("the step from GOV on NSV", 105, 3, ["INV-QTY-01", "NSV -> GSV"]),
    ("the step from GSV on GOV", 105, 3, ["INV-QTY-01", "GOV -> NSV"]),
    ("the step from TOV on NSV", 105, 3, ["INV-QTY-01", "NSV -> GOV"]),
    ("air and vacuum", 105, 3, ["INV-QTY-08", "InAir", "Vacuum"]),
    ("vacuum again", 105, 3, ["INV-QTY-08", "vacuum"]),
    ("hhv and lhv", 105, 3, ["INV-QTY-01", "Hhv", "Lhv"]),
    ("empty column", 105, 3, ["INV-QTY-01", "stream_day"]),
    ("empty column", 105, 3, ["INV-QTY-01", "calendar_day"]),
    ("ideal", 101, 3, ["INV-QTY-02"]),
    ("vast", 102, 3, ["INV-QTY-06"]),
]


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_043_2: {said}")


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def refusals(path):
    with open(path, encoding="utf-8") as lines:
        seen = [json.loads(line) for line in lines]
    for case, code, leaves, words in WANTED:
        found = [r for r in seen if (r["case"], r["code"], r["exit"], r["raised_by"]) == (case, code, leaves, "forl-qty")]
        demand(any(all(w in r["what"] for w in words) for r in found), f"{case}: wanted {code} with {words}, got {found}")
    # Nothing else than these laws and the codec refused anything.
    codes = {(r["code"], r["raised_by"]) for r in seen}
    demand(codes == {(101, "forl-qty"), (102, "forl-qty"), (105, "forl-qty"), (902, "forl-types")}, f"codes {sorted(codes)}")


def planted(path):
    with open(path, encoding="utf-8") as text:
        cases = re.findall(r"BD0432-CASE (.*)$", text.read(), re.M)
    demand([json.loads(c) for c in cases] == [{"honest": True, "planted": False}], f"the meter in the basis: {cases}")


if __name__ == "__main__":
    {f.__name__: f for f in (ran, refusals, planted)}[sys.argv[1]](*sys.argv[2:])
