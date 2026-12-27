"""second.py HOURS.tsv PROOF.jsonl AIR.jsonl: works out again what each chimney gave off, without FORL.

HOURS.tsv is what `refinery_month keep` prints (every stream of a settled hour, its molecules in micromoles), PROOF.jsonl what `refinery_month proof` prints (which hours ran under which
setting), AIR.jsonl what `refinery_month air` prints for the same months. Nothing here knows the names of chimneys: a stream that leaves with free oxygen or sulfur dioxide is one. What carbon
dioxide leaves in other streams is told at the end, for the setting with the most of it."""
import json
import sys

# CIAAW's abridged standard atomic weights: C 12.011, O 15.999, S 32.06.
CO2, SO2 = 12.011 + 2 * 15.999, 32.06 + 2 * 15.999
# Places of the molecules in the text of the hours: carbon dioxide, oxygen, sulfur dioxide.
AT_CO2, AT_O2, AT_SO2 = 22, 27, 28
# Half of the last digit that FORL prints for carbon dioxide and for sulfur dioxide, t.
ROUNDED = 0.0005, 0.0000005

hours, beside = {}, []
for line in open(sys.argv[1], encoding="utf-8"):
    parts = line.rstrip("\n").split("\t")
    if len(parts) < 5:
        continue
    gone, sold = [], {}
    for part in parts[4:]:
        side, name, _, rows = part.split("|")
        there = {int(ix): quanta.split(",") for ix, quanta in (row.split(":") for row in rows.split())}
        umol = {ix: int(quanta[0]) + int(quanta[1]) / 1000 for ix, quanta in there.items() if len(quanta) == 2}
        if side == "leaves" and (umol.get(AT_O2, 0) > 0 or umol.get(AT_SO2, 0) > 0):
            gone.append((umol.get(AT_CO2, 0) * CO2 / 1e12, umol.get(AT_SO2, 0) * SO2 / 1e12))
        elif side == "leaves" and umol.get(AT_CO2, 0) > 0:
            sold[name] = umol[AT_CO2] * CO2 / 1e12
    hours[parts[0]] = gone
    beside.append((sum(sold.values()) / sum(co2 for co2, _ in gone), parts[0], sold))

said = {}
for line in open(sys.argv[3], encoding="utf-8"):
    if line.startswith("{"):
        row = json.loads(line)
        if "air" in row:
            said.setdefault(row["month"], []).append(row)

worst, months = 0.0, 0
for line in open(sys.argv[2], encoding="utf-8"):
    if not line.startswith("{") or '"worths"' not in line:
        continue
    month = json.loads(line)
    ran = [(month["settings"][setting]["setting"], count) for _, _, setting, count in month["ran"]]
    chimneys = zip(*([(co2 * count, so2 * count) for co2, so2 in hours[setting]] for setting, count in ran))
    mine = sorted((sum(co2 for co2, _ in chimney), sum(so2 for _, so2 in chimney)) for chimney in chimneys)
    rows = said[month["proof"]]
    theirs = sorted((row["co2_t"], row["so2_t"]) for row in rows if "chimney" in row)
    whole = next(row for row in rows if "chimney" not in row)
    assert len(mine) == len(theirs), (len(mine), len(theirs))
    mine.append((sum(one[0] for one in mine), sum(one[1] for one in mine)))
    theirs.append((whole["co2_t"], whole["so2_t"]))
    apart = max(max(0, abs(a - b) - half) / b for one, other in zip(mine, theirs) for a, b, half in zip(one, other, ROUNDED))
    assert whole["hours"] == sum(count for _, count in ran)
    worst, months = max(worst, apart), months + 1
    print(f"month {month['proof']}: {len(mine) - 1} chimneys, {mine[-1][0]:.1f} t of CO2 and {mine[-1][1]:.2f} t of SO2; farthest apart {1e6 * apart:.1f} in a million beyond what printing rounds")
print(f"{months} months, farthest apart {1e6 * worst:.1f} in a million")
most, setting, sold = max(beside)
sold = ", ".join(f"{name} {1000 * tons:.2f} kg" for name, tons in sold.items())
print(f"carbon dioxide that leaves by no chimney, in an hour at {setting}, the most of {len(beside)} settings: {sold}; {1e6 * most:.0f} in a million of the chimneys'")
sys.exit(0 if months and worst < 1e-4 and most < 1e-4 else 1)
