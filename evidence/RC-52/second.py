"""second.py PRICES.tsv SETTINGS.jsonl HISTORY.jsonl: the past once more, without FORL.

SETTINGS.jsonl is what `refinery_month settings ...` printed: the tons that an hour makes, to the kilogram. HISTORY.jsonl is what `refinery_month history` printed for
the same settings. Sold as what, and at how many tons a barrel, is typed in here again. Ends with 1 if a line differs by more than the rounding of the tons can explain.
Then the question whether one setting is best in every month is asked again under other readings of the prices that the survey does not have."""
import json
import sys

SOLD = {
    "lpg": ("propane", 0.0806),
    "gasoline": ("gasoline", (0.1181 + 0.1155) / 2),
    "kerosene": ("jet", 0.1294),
    "diesel": ("fuel-oil-no-2", 0.1342),
    "coker-naphtha": ("gasoline", 0.1158),
    "heavy-oil": ("residual-over-1-sulfur", 0.1528),
}
CRUDE = "crude-20-25-api"
CRUDE_T = 0.910 * 0.99904 * 0.158987294928
BARRELS = 637.5 / CRUDE_T
USUAL = "1000/1000/1000"

price = {}
with open(sys.argv[1], encoding="utf-8") as table:
    for line in list(table)[1:]:
        series, year, *cells = line.rstrip("\n").split("\t")
        for month, cell in enumerate(cells, 1):
            if cell not in ("NA", "-", "W"):
                price[series, int(year), month] = float(cell)
wanted = {series for series, _ in SOLD.values()} | {CRUDE}
months = [(y, m) for y in range(1983, 2023) for m in range(1, 13) if all((s, y, m) in price for s in wanted)]


def lines(path):
    with open(path, encoding="utf-8") as file:
        return [json.loads(line) for line in file if line.startswith("{")]


hours = {line["setting"]: line["tons_an_hour"] for line in lines(sys.argv[2]) if "tons_an_hour" in line}
refused = sum("refused" in line for line in lines(sys.argv[2]))
told = lines(sys.argv[3])


def usd_t(series, tons, at):
    return price[(series, *at)] * 42 / tons


def as_told(tons, at, usual):
    return {stock: tons[stock] * usd_t(*SOLD[stock], at) for stock in SOLD}


def kerosene_beyond(tons, at, usual):
    """What a wider cut adds to the kerosene may freeze too early for jet fuel. Here it is sold as fuel oil."""
    all_ = as_told(tons, at, usual)
    more = max(0.0, tons["kerosene"] - usual["kerosene"])
    all_["kerosene"] += more * (usd_t("fuel-oil-no-2", 0.1342, at) - usd_t("jet", 0.1294, at))
    return all_


def sour_naphtha(tons, at, usual):
    return as_told(tons, at, usual) | {"coker-naphtha": tons["coker-naphtha"] * usd_t("residual-over-1-sulfur", 0.1528, at)}


def heavy(share):
    def reading(tons, at, usual):
        return as_told(tons, at, usual) | {"heavy-oil": tons["heavy-oil"] * share * usd_t("fuel-oil-no-2", 0.1342, at)}
    return reading


def margins(reading):
    usual = hours[USUAL]
    return {s: [sum(reading(t, at, usual).values()) / BARRELS - price[(CRUDE, *at)] for at in months] for s, t in hours.items()}


def mean(values):
    values = list(values)
    return sum(values) / len(values) if values else 0.0


own = margins(as_told)
best = [max(own, key=lambda s: own[s][i]) for i in range(len(months))]
differs = 0


def hold(what, said, found, room):
    global differs
    if abs(said - found) > room:
        differs += 1
        print(f"DIFFERS {what}: {said} and {found:.5f}")


years = [line for line in told if "year" in line]
count = 0
for line in years:
    here = [i for i, at in enumerate(months) if at[0] == line["year"]]
    for key, found in (("months", len(here)), ("crude_usd_a_barrel", mean(price[(CRUDE, *months[i])] for i in here)),
                       ("usual_usd_a_barrel", mean(own[USUAL][i] for i in here)), ("best_usd_a_barrel", mean(own[best[i]][i] for i in here))):
        hold(f"{line['year']} {key}", line[key], found, 0.0051 + 0.001)
        count += 1
[last] = [line for line in told if "settings" in line]
pairs = [(i, i + 1) for i in range(len(months) - 1) if 12 * months[i][0] + months[i][1] + 1 == 12 * months[i + 1][0] + months[i + 1][1]]
over = {s: mean(own[s][b] for _, b in pairs) for s in own}
one = max(over, key=over.get)
chosen = [best[b] for _, b in pairs]
for key, found in (("settings", len(hours)), ("months", len(pairs)), ("usual_usd_a_barrel", over[USUAL]), ("one_usd_a_barrel", over[one]),
                   ("by_last_month_usd_a_barrel", mean(own[best[a]][b] for a, b in pairs)), ("by_the_month_usd_a_barrel", mean(own[best[b]][b] for _, b in pairs)),
                   ("best_ones", len(set(chosen))), ("changes", sum(x != y for x, y in zip(chosen, chosen[1:])))):
    hold(key, last[key], found, 0.0011)
    count += 1
if last["one"] != one:
    differs += 1
    print("DIFFERS the one setting:", last["one"], one)
print(f"{len(hours)} settings run, {refused} are refused; {len(months)} months, {len(pairs)} of them behind another; {count + 1} numbers compared, {differs} differ")

a_year = BARRELS * 24 * 365.25 / 1e6
print(f"{BARRELS * 24:.0f} barrels a day. {one} instead of {USUAL}: {over[one] - over[USUAL]:.4f} USD a barrel, {(over[one] - over[USUAL]) * a_year:.2f} million a year")
print("other readings of the prices: the setting that is best over all, in how many months it is the best, and what changing by the month's own prices adds to it")
for name, reading in (("as told", as_told), ("kerosene beyond the usual sold as fuel oil", kerosene_beyond), ("coker naphtha sold as residual oil", sour_naphtha),
                      ("heavy oil at 80 in 100 of fuel oil by the ton", heavy(0.8)), ("heavy oil at 90 in 100", heavy(0.9)), ("heavy oil at 100 in 100", heavy(1.0))):
    all_ = margins(reading)
    top = [max(all_, key=lambda s: all_[s][i]) for i in range(len(months))]
    sums = {s: mean(v) for s, v in all_.items()}
    first = max(sums, key=sums.get)
    gain = mean(all_[top[i]][i] for i in range(len(months))) - sums[first]
    print(f"  {name}: {first} in {top.count(first)} of {len(months)}, {len(set(top))} different ones, {gain:.4f} USD a barrel")
sys.exit(1 if differs else 0)
