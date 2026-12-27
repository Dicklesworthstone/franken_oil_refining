"""second.py HOURS.tsv PROOF.jsonl CERTIFY.jsonl: works the certificates of the month's diesel out again, without FORL and by another way.

HOURS.tsv is what `refinery_month keep` prints (every stream of a settled hour, in atoms and molecules), PROOF.jsonl what `refinery_month proof` prints (which hours ran under which setting,
and what was sold when), CERTIFY.jsonl what `refinery_month certify` prints for the same months.

FORL fills, samples, releases and empties tanks hour by hour. Here no tank is ever filled. All diesel lies on one line, in the order in which it was made: first what the month opens with, then
a mark wherever a tank was closed. The sales lie on a second line in the order in which they were asked for. A ton at a place of the line is covered when both have happened: it was asked for,
and the laboratory has answered for the piece between two marks in which it lies. A piece keeps a tank from the hour in which its first ton is made until its last ton is covered, and the most
pieces that do so at once are the tanks that are needed. The sulfur, the tons of cycle oils that fit (one division for each piece) and their worth come from the atoms and the prices.

What the two share is the rule of the game: a tank has room for a day of the usual diesel and is closed when another hour of the most that the month makes would not fit, what was made first is
sold first, and the hour's diesel comes before the hour's sales. An error in that rule itself would show in neither."""
import json
import math
import sys

# CIAAW's abridged standard atomic weights: C, H, S, N, O, Ni, V. A cut's atoms are written in this order, in micromoles.
WEIGHTS = 12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942
# The pure compounds, by their places in the text of the hours: hydrogen, paraffins C1 to C10, naphthenes and aromatics C6 to C10, and hydrogen sulfide.
PURE = {0: (0, 2, 0), 25: (0, 2, 1)}
PURE |= {n: (n, 2 * n + 2, 0) for n in range(1, 11)}
PURE |= {n + 5: (n, 2 * n, 0) for n in range(6, 11)}
PURE |= {n + 10: (n, 2 * n - 6, 0) for n in range(6, 11)}
LIMIT, TANK_HOURS, OPENING_TANKS, DAY, NEVER = 0.002, 24, 2, 24, math.inf
DIESEL, HEAVY_OIL = 4, 6
A_GRAM = 1e-6

hours = {}
for line in open(sys.argv[1], encoding="utf-8"):
    parts = line.rstrip("\n").split("\t")
    if len(parts) < 5:
        continue
    streams = {"diesel": (0.0, 0.0), "cycle oils": (0.0, 0.0)}
    for part in parts[4:]:
        side, name, _, rows = part.split("|")
        if side != "leaves" or name not in streams:
            continue
        mass = sulfur = 0.0
        for row in rows.split():
            place, amounts = row.split(":")
            amounts = [int(one) for one in amounts.split(",")]
            # A pure compound has two numbers, its amount and thousandths of the last digit. A cut has one for each element.
            atoms = amounts if len(amounts) > 2 else [each * amounts[0] for each in PURE[int(place)]]
            mass += sum(weight * count for weight, count in zip(WEIGHTS, atoms)) / 1e12
            sulfur += WEIGHTS[2] * atoms[2] / 1e12
        streams[name] = mass, sulfur
    hours[parts[0]] = streams

ROOM = hours["1000/1000/1000"]["diesel"][0] * TANK_HOURS


def pieces(ran):
    """What lies between two marks: the hour of its first ton, the hour in which it was closed (or None), and the settings of its hours."""
    most = max(hours[setting]["diesel"][0] for _, setting in ran)
    out, open_one, holds = [], None, 0.0
    for hour, setting in ran:
        made = hours[setting]["diesel"][0]
        if not made:
            continue
        if open_one is None:
            open_one, holds = [hour, None, []], 0.0
        holds += made
        open_one[2].append(setting)
        if holds + most > ROOM + A_GRAM:
            open_one[1] = hour + 1
            out.append(open_one)
            open_one = None
    return out + ([open_one] if open_one else [])


def weigh(settings, name):
    return [math.fsum(hours[one][name][k] for one in settings) for k in (0, 1)]


def cover(line, asked, answered, end):
    """For each sale: covered at once, still missing, waited. For each piece: when its last ton was covered. `line` holds the end of each piece on the line."""
    sales, emptied, total = [], [NEVER] * len(line), 0.0
    for at, tons in asked:
        first, total = total, total + tons
        at_once, last = 0.0, at
        for number, stop in enumerate(line):
            start = line[number - 1] if number else 0.0
            tons_here = min(total, stop) - max(first, start)
            if tons_here <= A_GRAM or answered[number] > end:
                continue
            last = max(last, answered[number])
            at_once += tons_here if answered[number] <= at else 0.0
            if total >= stop - A_GRAM:
                emptied[number] = max(at, answered[number])
        here = sum(max(0.0, min(total, stop) - max(first, line[n - 1] if n else 0.0)) for n, stop in enumerate(line) if answered[n] <= end)
        missing = tons - here
        sales.append((tons, at_once, max(0.0, missing), (end if missing > A_GRAM else last) - at))
    return sales, emptied


def judge(month, lab):
    ran = [(at + n, month["settings"][setting]["setting"]) for at, _, setting, count in month["ran"] for n in range(count)]
    asked = [(at, fg / 1e21) for at, tank, fg in month["sold"] if tank == DIESEL]
    days = len(month["prices"])
    made = pieces(ran)
    line, answered = [ROOM * (n + 1) for n in range(OPENING_TANKS)], [0] * OPENING_TANKS
    for _, closed, settings in made:
        line.append(line[-1] + weigh(settings, "diesel")[0])
        answered.append(NEVER if closed is None else closed + lab)
    sales, emptied = cover(line, asked, answered, days * DAY)
    # A sale of an hour comes after what was made until then, so a tank that is emptied at hour h takes diesel from hour h on.
    begins = [-1] * OPENING_TANKS + [first for first, _, _ in made]
    in_use = [sum(begins[k] <= at < emptied[k] for k in range(len(line))) for at in begins[OPENING_TANKS:]]
    out = {
        "tanks_needed": max([OPENING_TANKS, *in_use]),
        "sold_t": sum(sale[0] for sale in sales),
        "covered_at_once_t": sum(sale[1] for sale in sales),
        "not_covered_at_the_end_t": sum(sale[2] for sale in sales),
        "longest_wait_hours": max((sale[3] for sale in sales), default=0),
    }
    sums = dict.fromkeys(("diesel_made_t", "sulfur_t", "cycle_oils_made_t", "cycle_oils_that_fit_t", "worth_usd"), 0.0)
    for _, closed, settings in made:
        mass, sulfur = weigh(settings, "diesel")
        oil, oil_sulfur = weigh(settings, "cycle oils")
        fits = math.floor(min((LIMIT * mass - sulfur) / (oil_sulfur / oil - LIMIT), oil))
        # The prices are those of the morning before the tank was closed, and a tank that is still open when the month ends counts the last one.
        price = month["prices"][min((closed or days * DAY) // DAY, days - 1)]
        for name, value in (("diesel_made_t", mass), ("sulfur_t", sulfur), ("cycle_oils_made_t", math.floor(oil)), ("cycle_oils_that_fit_t", fits),
                            ("worth_usd", fits * max(0, price[DIESEL] - price[HEAVY_OIL]) / 100)):
            sums[name] += value
    out |= sums
    out["sulfur_ppm"] = 1e6 * out["sulfur_t"] / out["diesel_made_t"]
    out["sulfur_given_away_kg"] = 1000 * (LIMIT * out["diesel_made_t"] - out.pop("sulfur_t"))
    return out


# How far a number may lie apart: hours, tanks and whole tons not at all, tons and parts in a million by their last printed digit and by what atomic weights and rounded atoms move.
EXACT = {"tanks_needed", "tanks_needed_without_the_wait", "longest_wait_hours", "cycle_oils_made_t", "cycle_oils_that_fit_t"}
ROUNDED = {"worth_usd": 1.0, "sulfur_ppm": 0.1, "sulfur_given_away_kg": 1.0}

if __name__ == "__main__":
    said = {}
    for text in open(sys.argv[3], encoding="utf-8"):
        if text.startswith("{"):
            row = json.loads(text)
            said.setdefault(row["month"], {}).update(row)
    faults = numbers = 0
    seen = set()
    for text in open(sys.argv[2], encoding="utf-8"):
        month = json.loads(text) if text.startswith("{") else {}
        if "worths" not in month or month["proof"] not in said:
            continue
        row = said[month["proof"]]
        seen.add(month["proof"])
        mine = judge(month, row["lab_hours"])
        mine["tanks_needed_without_the_wait"] = judge(month, 0)["tanks_needed"]
        for name, value in mine.items():
            numbers += 1
            if abs(value - row[name]) > (0 if name in EXACT else ROUNDED.get(name, 0.2)):
                faults += 1
                print(f"month {month['proof']}, {name}: {value:.3f} here, {row[name]} there")
    print(f"{len(seen)} months, {numbers} numbers, {faults} of them do not agree")
    sys.exit(0 if seen and seen == set(said) and not faults else 1)
