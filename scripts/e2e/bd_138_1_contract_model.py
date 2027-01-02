"""What bd_138_1_contract_model.sh asks `contract_terms`, and what has to come back. The numbers are worked out here again. Exit 0 if all is there."""
import datetime
import hashlib
import json
import math
import random
import re
import sys
from fractions import Fraction

PAIRS = 100_000
FAMILIES = {
    "crude_offer": ("crude_offer", "physical", 1),
    "term_supply": ("term_supply", "physical", 1),
    "product_sale": ("product_sale", "physical", 1),
    "nomination": ("nomination", "nomination", 0),
    "exchange": ("exchange", "exchange", 2),
    "supply_and_offtake": ("supply_and_offtake", "supply_and_offtake", 2),
    "crack_swap": ("hedge", "financial", 0),
    "cash_swap": ("hedge", "financial", 0),
    "option": ("hedge", "financial", 0),
    "credit_line": ("credit_line", "credit", 0),
    "letter_of_credit": ("letter_of_credit", "credit", 0),
    "guarantee": ("guarantee", "credit", 0),
}


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_138_1: {said}")


def load(path):
    with open(path, encoding="utf-8") as text:
        return json.load(text, parse_float=Fraction, parse_int=Fraction)


def rows(path):
    with open(path, encoding="utf-8") as lines:
        return [json.loads(line) for line in lines]


def one(path):
    answers = rows(path)
    demand(len(answers) == 1, f"{path} has {len(answers)} answers")
    return answers[0]


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def read(contracts, answers):
    said = {row["name"]: row for row in rows(answers)}
    demand(set(said) == set(load(contracts)) == set(FAMILIES), f"not every contract was read: {sorted(said)}")
    for name, want in FAMILIES.items():
        row = said[name]
        demand((row["kind"], row["family"], row["legs"]) == want, f"{name}: {row}")
        demand(row["may_be_fitted"] == (name != "crude_offer"), f"{name}: who may fit it? {row}")
    demand(len({row["digest"] for row in said.values()}) == len(said), "two contracts have one digest")


def spoil(contracts, into):
    """Seven contracts that are none: each lacks a term, at whatever depth, or has one of another family."""
    with open(contracts, encoding="utf-8") as text:
        good = json.load(text)
    again = lambda name: json.loads(json.dumps(good[name]))
    no_window, no_title, no_risk = again("term_supply"), again("product_sale"), again("exchange")
    del no_window["legs"][0]["price"]["window"]
    del no_title["legs"][0]["title_transfer"]
    del no_risk["legs"][1]["risk_of_loss"]
    no_bank, no_method = again("crude_offer"), again("crude_offer")
    del no_bank["payment"]["instrument"]
    del no_method["legs"][0]["quality"]["test_method"]
    paper, line = again("cash_swap"), again("credit_line")
    paper["title_transfer"] = {"with": "delivery"}
    line["risk_of_loss"] = {"port": "home-port"}
    spoiled = {"no_window": no_window, "no_title": no_title, "no_risk": no_risk, "no_instrument": no_bank, "no_method": no_method, "swap_with_title": paper, "credit_with_risk": line}
    with open(into, "w", encoding="utf-8") as out:
        json.dump(spoiled, out, indent=1)


def refused(answers, spoiled, into):
    foreign = "contract_family_field_inapplicable"
    want = {
        "no_window": (None, "window"),
        "no_title": (None, "title_transfer"),
        "no_risk": (None, "risk_of_loss"),
        "no_instrument": (None, "instrument"),
        "no_method": (None, "test_method"),
        "swap_with_title": (foreign, "title_transfer"),
        "credit_with_risk": (foreign, "risk_of_loss"),
    }
    with open(spoiled, encoding="utf-8") as text:
        asked = json.load(text)
    said = {row["name"]: row for row in rows(answers)}
    demand(set(said) == set(want), f"other contracts were refused: {sorted(said)}")
    with open(into, "a", encoding="utf-8") as out:
        for name, (subcase, field) in want.items():
            row = said[name]
            got = (row["answer"], row["code"], row["key"], row["subcase"], row["exit"], row["raised_by"], row["fix"])
            demand(got == ("refused", 821, "contract_incomplete", subcase, 3, "forl-contract", "supply_input"), f"{name}: {row}")
            demand(f"`{field}`" in row["what"], f"{name} does not say which field: {row['what']}")
            demand(row["class"] == "Commercial", f"{name}: {row}")
            # The contract that brought it about, by its digest, and what has to be supplied.
            trigger = hashlib.sha256(json.dumps(asked[name], sort_keys=True).encode()).hexdigest()
            out.write(json.dumps(row | {"fix_field": None if subcase else field, "input_sha256": trigger}) + "\n")


def sign(right, old, level):
    right, old, level = one(right), one(old), one(level)
    demand((Fraction(right["differential"]), Fraction(right["invoice_with_stated"]), right["fits"]) == (-10, 90, True), f"{right}")
    demand((Fraction(old["differential"]), Fraction(old["invoice_with_stated"]), old["fits"]) == (-10, 110, False), f"{old}")
    demand((Fraction(level["differential"]), level["fits"]) == (0, True), f"{level}")


def worlds(after, before):
    """Pairs of windows with mean 100 and deviation 5, each with its mirror image."""
    draw = random.Random(1381)
    with open(after, "w", encoding="utf-8") as seen, open(before, "w", encoding="utf-8") as unseen:
        n = 0
        for _ in range(PAIRS):
            a, b = (round(5 * draw.gauss(), 6) for _ in range(2))
            for s in (1, -1):
                pair = f"{100 + s * a:.6f} {100 + s * b:.6f}"
                seen.write(f"{n} {pair}\n")
                unseen.write(f"0 {pair}\n")
                n += 1


def worth(seen, after, before):
    after, before = one(after), one(before)
    with open(seen, encoding="utf-8") as lines:
        pairs = [[Fraction(usd) for usd in line.split()[1:]] for line in lines]
    demand(Fraction(after["bound"]) == sum(a for a, _ in pairs) / len(pairs) == 100, f"{after}")
    demand(Fraction(after["free"]) == sum(min(pair) for pair in pairs) / len(pairs), f"{after}")
    exact = 5 / math.sqrt(math.pi)
    # The mean of so many independent pairs has a deviation of 2.13 over their root.
    demand(abs(float(Fraction(after["worth"])) - exact) < 5 * 2.13 / math.sqrt(PAIRS), f"worth {float(Fraction(after['worth']))}, and {exact} is right")
    demand((Fraction(before["free"]), Fraction(before["worth"])) == (100, 0), f"{before}")


def quotes(into):
    """An index that nobody quotes at the weekend, a cargo loaded on a Wednesday, and its gravity."""
    first = datetime.date(2027, 3, 1)
    days = [first + datetime.timedelta(n) for n in range(31)]
    usd = {day: round(78.5 + 0.37 * n - 0.011 * n * n, 4) for n, day in enumerate(days)}
    said = [{"index": "sea-crude", "day": day.isoformat(), "usd": "closed" if day.weekday() > 4 else usd[day]} for day in days]
    facts = {
        "quotes": said,
        "happened": [{"event": "loading", "day": "2027-03-10"}],
        "measured": [{"property": "api", "is": 33.85}],
        "barrels": 951234.5,
    }
    with open(into, "w", encoding="utf-8") as out:
        json.dump(facts, out, indent=1)


def priced(contracts, quotes, answer):
    leg = load(contracts)["crude_offer"]["legs"][0]
    facts, said = load(quotes), one(answer)
    loaded = facts["happened"][0]["day"]
    after = [row["usd"] for row in facts["quotes"] if row["day"] > loaded and row["usd"] != "closed"][:5]
    price, gravity = leg["price"], leg["price"]["escalators"][0]
    lines = {
        "sea-crude": sum(after) / 5,
        "differential": price["differential"],
        "api": (facts["measured"][0]["is"] - gravity["from"]) / gravity["step"] * gravity["usd"],
        "volume_tolerance": leg["options"][0]["premium_usd_a_bbl"],
    }
    demand({k: Fraction(usd) for k, usd in said["lines"].items()} == lines, f"{said['lines']} and not {lines}")
    usd = sum(lines.values())
    cents = usd * facts["barrels"] * 100
    demand(Fraction(said["usd_a_bbl"]) == usd, f"{said['usd_a_bbl']} and not {usd}")
    demand((said["cents"], Fraction(said["left_out_cents"])) == (round(cents), cents - round(cents)), f"{said} and not {cents} cents")


def digests(*paths):
    for path in paths:
        with open(path, "rb") as data:
            print(hashlib.sha256(data.read()).hexdigest(), path)


if __name__ == "__main__":
    VERBS = {f.__name__: f for f in (ran, read, spoil, refused, sign, worlds, worth, quotes, priced, digests)}
    VERBS[sys.argv[1]](*sys.argv[2:])
