"""What bd_043_3_amounts_money.sh has to find, and what it plants for lint L-6. Exit 0 if all is as it should be."""
import json
import pathlib
import re
import sys

# The case, its code, exit and raiser, and the words that its refusal has to hold.
WANTED = [
    ("a full column", 102, 3, "forl-qty", ["INV-QTY-06", "the H column holds"]),
    ("a full column", 102, 3, "forl-qty", ["INV-QTY-06", "the other column holds"]),
    ("an amount", 102, 3, "forl-qty", ["INV-QTY-06"]),
    ("money", 102, 3, "forl-qty", ["INV-QTY-06"]),
    ("a rounding", 102, 3, "forl-qty", ["INV-QTY-06"]),
    ("a fraction", 102, 3, "forl-qty", ["INV-QTY-06"]),
    ("two volumes", 105, 3, "forl-qty", ["INV-QTY-01", "Nsv", "Gsv"]),
    ("a net price", 105, 3, "forl-qty", ["INV-QTY-01", "Nsv", "Gsv"]),
    ("a vague price", 105, 3, "forl-qty", ["INV-QTY-01", "bbl"]),
    ("a price by the day", 105, 3, "forl-qty", ["INV-QTY-01", "bbl/d"]),
    ("a public rate in a game", 109, 3, "forl-types", ["as_of_axis_mismatch"]),
    ("a game's rate outside", 109, 3, "forl-types", ["as_of_axis_mismatch"]),
    ("another game's rate", 109, 3, "forl-types", ["as_of_cross_world"]),
    ("a price", 902, 5, "forl-types", ["forl.qty.unit_price.v1"]),
    ("a rounding", 902, 5, "forl-types", ["forl.qty.rounding_event.v1"]),
]
# In a crate of layer K: each is a public function with a float that lint L-6 has to find.
PLANTED = {
    "planted_crack_margin": "pub fn planted_crack_margin(temperature_k: f64) -> f64 {\n    temperature_k\n}\n",
    "planted_receipt": "pub fn planted_receipt(crude_barrels: f64) -> bool {\n    crude_barrels > 0.0\n}\n",
}
HOME = "crates/forl-balance/src/lib.rs"


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_043_3: {said}")


def lines(path):
    with open(path, encoding="utf-8") as text:
        return [json.loads(line) for line in text if line.strip()]


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def refusals(path):
    seen = lines(path)
    for case, code, leaves, raiser, words in WANTED:
        found = [r for r in seen if (r["case"], r["code"], r["exit"], r["raised_by"]) == (case, code, leaves, raiser)]
        demand(any(all(w in r["what"] for w in words) for r in found), f"{case}: wanted {code} with {words}, got {found}")
    codes = {(r["code"], r["raised_by"]) for r in seen}
    demand(codes == {(102, "forl-qty"), (105, "forl-qty"), (109, "forl-types"), (902, "forl-types")}, f"codes {sorted(codes)}")


def rounding(path):
    with open(path, encoding="utf-8") as text:
        found = re.findall(r"BD0433-ROUNDING (.*)$", text.read(), re.M)
    demand([json.loads(f) for f in found] == [{"apart": 0, "together": 1}], f"two half cents: {found}")


def plant(root):
    with open(pathlib.Path(root) / HOME, "a", encoding="utf-8") as source:
        source.write("\n" + "\n".join(PLANTED.values()))


def spoil(root):
    (pathlib.Path(root) / "crates/forl-balance/Cargo.toml").write_text("[package\n", encoding="utf-8")


def lint(honest, planted):
    found = [r for r in lines(honest) if r["kind"] == "finding"]
    demand(not found, f"L-6 finds {found} in the workspace")
    found = [r for r in lines(planted) if r["kind"] == "finding"]
    demand(sorted(r["item"] for r in found) == sorted(PLANTED), f"L-6 finds {found} where {sorted(PLANTED)} were planted")
    demand(all((r["rule"], r["file"]) == ("L-6", HOME) and r["item"] in r["signature"] for r in found), f"a finding is wrong: {found}")


if __name__ == "__main__":
    {f.__name__: f for f in (ran, refusals, rounding, plant, spoil, lint)}[sys.argv[1]](*sys.argv[2:])
