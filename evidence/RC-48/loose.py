"""loose.py FILE: the least ceiling that the problem behind check_month.py allows for each month of FILE, by SciPy's HiGHS, in dollars. Twice: as it is, and with no crude left
on a ship. A ceiling can never be lower than this, whatever its worths. Shares no code with FORL and none with check_month.py. Needs numpy and scipy.
It is evidence/RC-44/loose.py but for the price at the end, which is the last morning's."""
import json
import sys

import numpy as np
from scipy.optimize import linprog
from scipy.sparse import lil_matrix

FG = 1e21  # femtograms in a ton


def solve(m, stay):
    tanks, days, menu = len(m["tanks"]), len(m["prices"]), m["settings"]
    crude = m["crude_fg_h"] / FG
    ships = [0.0] * days
    for hour, hours in m["ships"]:
        ships[hour // 24] += crude * hours
    # A day: what is sold of each product, what each tank holds after the sales, hours of each setting and of standing, crude left on a ship, what each tank
    # holds in the evening, and the crude that the refinery did not take so far.
    width = (tanks - 1) + tanks + len(menu) + 1 + 1 + tanks + 1
    n = width * days
    sold, morning = 0, tanks - 1
    runs = morning + tanks
    stands, left, evening = runs + len(menu), runs + len(menu) + 1, runs + len(menu) + 2
    idle = evening + tanks
    gain, low, high = np.zeros(n), np.zeros(n), np.full(n, np.inf)
    rows, right = [], []
    fixed = 0.0
    for day, prices in enumerate(m["prices"]):
        at = day * width
        for tank in range(1, tanks):
            gain[at + sold + tank - 1] = prices[tank]
            high[at + sold + tank - 1] = m["jetty_fg"][tank] / FG
        for tank, one in enumerate(m["tanks"]):
            high[at + morning + tank] = high[at + evening + tank] = one["room_fg"] / FG
        for k, one in enumerate(menu):
            gain[at + runs + k] = -one["wear_cents_h"]
        high[at + left] = ships[day] if stay else 0.0
        gain[at + left] = prices[0]
        fixed -= ships[day] * prices[0]
        rows.append({at + runs + k: 1.0 for k in range(len(menu) + 1)})
        right.append(24.0)
        for tank, one in enumerate(m["tanks"]):
            before = one["opens_fg"] / FG if day == 0 else 0.0
            row = {at + morning + tank: 1.0}
            if day:
                row[at - width + evening + tank] = -1.0
            if tank:
                row[at + sold + tank - 1] = 1.0
            rows.append(row)
            right.append(before)
            row = {at + evening + tank: 1.0, at + morning + tank: -1.0}
            for k, setting in enumerate(menu):
                row[at + runs + k] = crude if tank == 0 else -setting["makes_fg_h"][tank - 1] / FG
            if tank == 0:
                row[at + left] = 1.0
            rows.append(row)
            right.append(ships[day] if tank == 0 else 0.0)
        row = {at + idle: 1.0, at + stands: -crude, at + left: 1.0}
        if day:
            row[at - width + idle] = -1.0
        rows.append(row)
        right.append(0.0)
    for tank, one in enumerate(m["tanks"]):
        gain[(days - 1) * width + evening + tank] = m["prices"][-1][tank]
        fixed -= one["opens_fg"] / FG * m["prices"][-1][tank]
    table = lil_matrix((len(rows), n))
    for k, row in enumerate(rows):
        for place, value in row.items():
            table[k, place] = value
    done = linprog(-gain, A_eq=table.tocsr(), b_eq=right, bounds=list(zip(low, high)), method="highs")
    assert done.status == 0, done.message
    return (fixed - done.fun) / 100


for text in open(sys.argv[1], encoding="utf-8"):
    if text.startswith("{") and "worths" in text:
        m = json.loads(text)
        most = m["most_cents"] / 100
        with_stay, without = solve(m, True), solve(m, False)
        print(f"month {m['proof']}: FORL's ceiling {most:,.0f}, the least that its problem allows {with_stay:,.0f}, with no crude left on a ship {without:,.0f} USD")
        assert with_stay <= most + 1 and without <= with_stay + 1
