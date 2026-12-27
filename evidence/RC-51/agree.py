"""agree.py READINGS.tsv FOLDER: do FORL's own words agree with second.py, which takes nothing from FORL? Part of RC-51's evidence.
FOLDER holds what `wash_day` printed: table.tsv, and NAME.jsonl for each campaign at a wash of 55,300 USD and gas at 4 USD/GJ.
Numbers are compared as FORL rounds them. Ends with code 1 if one of them differs."""
import json, pathlib, sys
sys.path.insert(0, sys.path[0]); import second as s
readings, folder = sys.argv[1], pathlib.Path(sys.argv[2])
asked, differs = 0, []


def same(what, forl, own, places):
    global asked
    asked += 1
    if abs(float(forl) - own) > 0.5001 * 10 ** -places:
        differs.append((what, forl, own))


table = [line.split("\t") for line in (folder / "table.tsv").read_text(encoding="utf-8").splitlines() if "\t" in line]
for line in table[1:]:
    r = dict(zip(table[0], line))
    end, _ = s.study(readings, r["campaign"], float(r["wash_usd"]), float(r["fuel_usd_gj"]), 0.85, 1.0, 5)
    name = (r["campaign"], r["wash_usd"], r["fuel_usd_gj"])
    if r["wash_on"] == "-" or end["said"] is None:
        asked += 1
        if (r["wash_on"] == "-") != (end["said"] is None):
            differs.append((name, "wash_on", r["wash_on"], end["said"]))
    else:
        same((*name, "wash_on"), r["wash_on"], end["said"], 0)
    ruled = end["said_cost"] if end["said"] else end["end_cost"]
    same((*name, "best"), r["best_known_afterwards"], end["best"], 0)
    same((*name, "end"), r["records_end"], end["end"], 0)
    same((*name, "rule dearer"), r["rule_dearer_in_100"], 100 * (ruled / end["best_cost"] - 1), 1)
    same((*name, "end dearer"), r["end_dearer_in_100"], 100 * (end["end_cost"] / end["best_cost"] - 1), 1)
for campaign in ("E05-P1", "E05-P3", "E02-P2"):
    said = [json.loads(line) for line in (folder / f"{campaign}.jsonl").read_text(encoding="utf-8").splitlines() if line.startswith("{")]
    end, told = s.study(readings, campaign, 55_300, 4, 0.85, 1.0, 5)
    days = [line for line in said if "day" in line]
    if len(days) != len(told):
        differs.append((campaign, "readings", len(days), len(told)))
    for forl, own in zip(days, told):
        for key, theirs, places in (("day", own["day"], 0), ("passes_mw", own["mw"], 3), ("clean_mw", own["clean_mw"], 3), ("sides_apart", own["sides_apart"], 3), ("loss_usd_a_day", own["usd_a_day"], 0), ("average_usd_a_day", own["average"], 0), ("right_for_usd", own["right_for"], 0)):
            same((campaign, own["day"], key), forl[key], theirs, places)
        asked += 1
        if (forl["say"] == "wash") != (own["usd_a_day"] >= own["average"]):
            differs.append((campaign, own["day"], "say", forl["say"]))
    last = said[-1]
    for key, own, in (("wash_on", end["said"]), ("wash_on_usd_a_day", end["said_cost"]), ("best_known_afterwards", end["best"]), ("best_usd_a_day", end["best_cost"]), ("records_end", end["end"]), ("end_usd_a_day", end["end_cost"])):
        same((campaign, key), last[key], own, 0)
print(asked, "numbers,", len(differs), "differ")
for one in differs[:20]:
    print(one)
sys.exit(1 if differs or not asked else 0)
