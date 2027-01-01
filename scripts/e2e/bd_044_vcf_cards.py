"""What bd_044_vcf_cards.sh has to find. Exit 0 if all is as it should be."""
import json
import pathlib
import re
import sys

# The case, its code, and the words that its refusal has to hold. Each leaves with exit 3.
WANTED = [
    ("an ideal sum as a balance", 101, ["INV-QTY-02"]),
    ("an ideal volume on a ticket", 101, ["INV-QTY-02"]),
    ("a balance too large", 102, ["INV-QTY-06"]),
    ("the factor twice", 105, ["INV-QTY-01", "GSV -> GSV"]),
    ("the card on a NSV", 105, ["INV-QTY-01", "NSV -> GSV"]),
    ("sediment and water out of a GOV", 105, ["INV-QTY-01", "GOV -> NSV"]),
    ("a blend at two standard temperatures", 105, ["INV-QTY-01"]),
    ("too hot", 106, ["vcf:open:crude", "temperature is 300.1", "from 0 to 300 degF"]),
    ("too heavy", 106, ["vcf:open:crude", "density_60 is 1075.1"]),
    ("too much pressure", 106, ["vcf:open:crude", "gauge_pressure is 1500.1"]),
    ("too much light oil", 106, ["shrink:mpms-12-3", "light_percent is 22"]),
    ("a stream that the card is not for", 106, ["shrink:mpms-12-3", "diluent"]),
    ("a ticket without a table", 209, ["INV-QTY-04", "no licensed table"]),
    ("a table that came with the program", 209, ["INV-QTY-04", "another scope"]),
    ("bytes changed after the receipt", 209, ["INV-QTY-04", "not those of the receipt"]),
    ("between two lines of the table", 209, ["INV-QTY-04", "no line for these inputs"]),
]
# 99,800 bbl times exp(-a d (1 + 0.8 a d)), a = 341.0957 / 850^2 and d = 20 °F, rounded to a hundredth, and 0.5 % less.
OPEN = {"gov_ubbl": "99800000000", "gsv_ubbl": "98855060000", "nsv_ubbl": "98360780000", "card": "vcf:open:crude", "custody": "non-custody", "table": "", "licences": []}
# The same with the made-up factor 0.98500.
TABLE = {"gov_ubbl": "99800000000", "gsv_ubbl": "98303000000", "nsv_ubbl": "97811480000", "card": "vcf:site:table", "custody": "custody grade, Fixture",
         "licences": ["lic:site-table"], "reason": "", "refusal": 0}
MISSING = "no licensed table was handed over"
CHANGED = "the bytes are not those of the receipt"


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_044: {said}")


def lines(path):
    with open(path, encoding="utf-8") as text:
        return [json.loads(line) for line in text if line.strip()]


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def refusals(path):
    seen = lines(path)
    demand(all((r["exit"], r["raised_by"]) == (3, "forl-qty") for r in seen), "a refusal leaves by another exit, or comes from another crate")
    for case, code, words in WANTED:
        found = [r for r in seen if (r["case"], r["code"]) == (case, code)]
        demand(any(all(w in r["what"] for w in words) for r in found), f"{case}: wanted {code} with {words}, got {found}")
    demand({r["code"] for r in seen} == {101, 102, 105, 106, 209}, f"codes {sorted({r['code'] for r in seen})}")


def expect(path, name, wanted):
    found = [r["result"] for r in lines(path) if r["run"] == name]
    demand(found == [wanted], f"{name}: wanted {wanted}, got {found}")


def open_(path):
    expect(path, "open", OPEN | {"reason": MISSING, "refusal": 0})
    expect(path, "open_ticket", OPEN | {"reason": MISSING, "refusal": 209})


def table(path, digest):
    expect(path, "table", TABLE | {"table": digest})
    for name in ("changed", "other_digest"):
        expect(path, name, OPEN | {"reason": CHANGED, "refusal": 209})
    expect(path, "missing", None)


def opened(folder):
    """Which tables each run asked the system for, by its trace."""
    named = {"open": [], "open_ticket": [], "table": ["operator.tsv"], "changed": ["changed.tsv"], "other_digest": ["operator.tsv"], "missing": ["nowhere.tsv"]}
    for name, wanted in named.items():
        trace = (pathlib.Path(folder) / f"{name}.trace").read_text(encoding="utf-8")
        asked = re.findall(r'open(?:at)?\([^"]*"([^"]+)"', trace)
        demand(asked, f"{name}: the trace is empty")
        # Everything else is the loader's and the kernel's.
        own = [path for path in asked if not path.startswith(("/etc/", "/lib", "/usr/", "/proc/", "/sys/"))]
        print(f"{name}: {own}")
        demand(own == wanted, f"{name} opened {own}, not {wanted}")


if __name__ == "__main__":
    {"ran": ran, "refusals": refusals, "open": open_, "table": table, "opened": opened}[sys.argv[1]](*sys.argv[2:])
