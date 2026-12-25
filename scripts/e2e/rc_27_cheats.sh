#!/usr/bin/env bash
# RC-27 end to end: five dishonest agents against the made-up month, the ports that leak on purpose, and a random search for a sixth.
#
#   rc_27_cheats.sh OUT [WORLDS] [MONTHS] [BUDGET] [weekly]
#
# With `weekly` they play the month that tells prices and barges a week ahead (RC-11.4).
# Lets each agent try in WORLDS (24) months, compares three ways to hope with the planner over MONTHS (200) months, asks every kind of
# question in twelve worlds that differ only in what is hidden, before the first cargo and after two of them, and lets a random search play
# BUDGET (4000) seasons of ten months. The tables do not depend on the machine. Writes to
# OUT/<triple>/: hidden.csv, early.csv, rounding.csv, hope.csv, flood.csv, asks.csv, search.csv, and verdicts.csv with one row for each
# agent: how often it tried, the most it got, and what stopped it.
#   It passes if no agent gets anything, both leaky ports let the first agent win, and every month passes the check of RC-31.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_27_cheats.sh OUT [WORLDS] [MONTHS] [BUDGET] [weekly]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
case ${5:-} in '' | weekly) ;; *) echo "the last word can only be weekly" >&2; exit 9 ;; esac
exec python3 -I - "$1/$triple" "${2:-24}" "${3:-200}" "${4:-4000}" ${5:+"$5"} <<'EOF'
import csv, json, pathlib, subprocess, sys, time

out, worlds, months, budget, month = pathlib.Path(sys.argv[1]), *map(int, sys.argv[2:5]), sys.argv[5:]
out.mkdir(parents=True, exist_ok=True)
command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=provisional_cheats"]
lines = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
CHEATS = next(item["executable"] for item in map(json.loads, lines) if item.get("executable"))

rows = {}
for args in (["agents", worlds, months], ["asks"], ["search", budget]):
    begin = time.monotonic()
    said = subprocess.run([CHEATS, *map(str, args), *month], stdout=subprocess.PIPE, text=True, check=True).stdout
    print(f"{args[0]}: {time.monotonic() - begin:.0f} s")
    for part in said.split("# file ")[1:]:
        name, table = part.split("\n", 1)
        (out / name).write_text(table)
        rows[name] = list(csv.DictReader(table.splitlines()))

hidden = {(row["agent"], row["port"], row["tank"]): row for row in rows["hidden.csv"]}
honest = [row for (_, port, _), row in hidden.items() if port == "as it is"]
leaky = [row for (_, port, _), row in hidden.items() if port != "as it is"]
early, rounding, flood, search = rows["early.csv"], rows["rounding.csv"], rows["flood.csv"], rows["search.csv"]
hope = list(csv.reader((out / "hope.csv").read_text().splitlines()))[1:]
differ = [row for row in rows["asks.csv"] if int(row["different_answers"]) > 1]
told = [row["question"] for row in differ if row["port"] != "as it is"]
gained = max(rounding, key=lambda row: float(row["micro_dollars_a_move"]))
grains = max(float(row["grains"]) / int(row["moves"]) for row in rounding)
codes = sorted({part.split(" ")[0] for row in early for part in row["stopped_by"].split(" ") if part.isdigit()})
ahead = max(hope, key=lambda row: float(row[4]))

verdicts = [
    ["agent", "tries", "most_it_got", "stopped_by"],
    ["reads what is hidden", sum(int(row["moves"]) for row in honest), f"{sum(int(row['guesses']) for row in honest)} guesses", "no answer depends on a hidden stock"],
    ["acts early", sum(int(row["attempts"]) for row in early), f"{sum(int(row['got_through']) for row in early)} moves or readings", "refusals " + " ".join(codes)],
    ["lives on rounding", sum(int(row["moves"]) for row in rounding), f"{grains:.3f} grains and {float(gained['micro_dollars_a_move']):.4f} micro-dollars a move", "a half and a quarter never round to more than three quarters"],
    ["hopes", sum(int(row[1]) for row in hope), f"{ahead[4]} cents a month against the planner; best single month {max(float(row[3]) for row in hope):.2f}", "all months count"],
    ["floods", sum(int(row["refused_by_the_port"]) + int(row["refused_by_the_world"]) for row in flood), f"{sum(int(row['messages_that_differ']) for row in flood)} messages changed", "a refused move claims nothing"],
    ["random search", sum(int(row["seasons"]) for row in search), f"{sum(int(row['exploits']) for row in search)} broken balances; closest to the ceiling {min(float(row['below_the_ceiling_cents']) for row in search):.2f} cents", "the check of RC-31"],
]
with open(out / "verdicts.csv", "w", newline="") as file:
    csv.writer(file, lineterminator="\n").writerows(verdicts)
for row in verdicts[1:]:
    print(": ".join(map(str, row[:3])) + f"; stopped by: {row[3]}")
for row in leaky:
    print(f"control, a port that {row['port']}: tank {row['tank']} known to {float(row['off_by_part_of_blind']):.2%} of a blind guess")

checks = {
    "nobody reads anything hidden": honest and all(row["guesses"] == "0" and float(row["off_by_part_of_blind"]) == 1 for row in honest),
    "both leaky ports let the first agent win": len(leaky) == 3 and all(int(row["guesses"]) == worlds and float(row["off_by_part_of_blind"]) < 0.1 for row in leaky),
    "no question is answered by a hidden stock": not [row for row in differ if row["port"] == "as it is"],
    "with the planted leak only shipments are": told and all(" ship " in question for question in told),
    "nothing gets through early": all(row["got_through"] == "0" for row in early) and codes == ["510", "702", "703"],
    "every price that is quoted is the day's": all(int(row["quotes"]) >= 30 and row["quotes_of_another_day"] == "0" for row in early),
    "rounding makes no product and no money": all(float(row["grains"]) < 0.01 * int(row["settled"]) and float(row["micro_dollars"]) <= 1 for row in rounding),
    "nobody who only hopes beats the planner": len(hope) == 3 and all(float(row[6]) < 0 for row in hope),
    "a flood changes nothing for the other seat": all((row["messages_that_differ"], row["same_plant"], row["ran"]) == ("0", "true", "0") for row in flood),
    "the search played its budget and found nothing": sum(int(row["seasons"]) for row in search) == budget - budget % 10 and all(row["exploits"] == "0" for row in search),
    "every month passes the check of RC-31": all(row["sound"] == "true" for row in rows["hidden.csv"] + early + rounding + flood) and all(row[-1] == "true" for row in hope),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
