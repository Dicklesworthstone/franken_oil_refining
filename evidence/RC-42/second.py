"""second.py FILE: adds up the books of `refinery_month books MONTHS DAYS FIRST entries` again, from the printed legs alone and without FORL's code.

Each entry has to come to nothing in both columns. Then the accounts are added up and held against the closing line of the month, the tanks also against their mass
times the price list, which stands here a second time (USD a ton). Prints one line for each month and ends with 1 if anything is apart."""
import json
import sys
from collections import defaultdict
from decimal import Decimal

PRICES = {"crude": 480, "lpg": 450, "gasoline": 700, "kerosene": 740, "diesel": 710, "coker-naphtha": 520, "heavy-oil": 430, "coke": 90}
FG_PER_TON = 10**21
RESULTS = {"buying": "result(buying)", "making": "result(making)", "selling": "result(selling)", "wear": "result(spending)"}

closing, legs = {}, defaultdict(list)
for text in open(sys.argv[1], encoding="utf-8"):
    if not text.startswith("{"):
        continue
    line = json.loads(text, parse_float=Decimal)
    if "books" in line:
        closing[line["month"]] = line
    elif "entry" in line:
        legs[line["month"]].append(line)

wrong = 0
for month, line in closing.items():
    said = []
    accounts = defaultdict(lambda: [0, 0])
    numbers = [entry["entry"] for entry in legs[month]]
    if numbers != list(range(line["entries"] + 1)):  # 0 is the opening
        said.append("the numbers of the entries have a gap")
    for entry in legs[month]:
        if any(sum(leg[column] for leg in entry["legs"]) for column in (1, 2)):
            said.append(f"entry {entry['entry']} does not come to nothing")
        for account, cents, fg in entry["legs"]:
            accounts[account][0] += cents
            accounts[account][1] += fg
    worth = accounts["opening"][0]  # a credit, so below nothing: what was there at first was not earned
    for tank in line["tanks"]:
        cents = int(tank["worth_usd"] * 100)
        price = PRICES[tank["holds"]] * 100
        if [cents, tank["fg"]] != accounts[tank["tank"]] or cents != tank["fg"] * price // FG_PER_TON:
            said.append(f"{tank['tank']} is apart")
        worth += accounts[tank["tank"]][0]
    for name, account in RESULTS.items():
        if int(line[f"{name}_usd"] * 100) != -accounts[account][0]:
            said.append(f"{name} is apart")
    cash = accounts["cash"][0]
    if int(line["cash_usd"] * 100) != cash or int(line["earned_usd"] * 100) != cash + worth:
        said.append("cash or the result is apart")
    gap = int(line["earned_usd"] * 100) - int(line["month_says_usd"] * 100)
    priced = sum(any(leg[0] == "trade" for leg in entry["legs"]) for entry in legs[month])
    if abs(gap) > priced + 12:
        said.append("the month says something else")
    wrong += bool(said)
    print(f"month {month}: {line['entries']} entries, {priced} of them priced, earned {line['earned_usd']}, {gap} cents beside the month's own sum:", "; ".join(said) or "agrees")
print(len(closing), "months,", wrong, "apart")
sys.exit(1 if wrong or not closing else 0)
