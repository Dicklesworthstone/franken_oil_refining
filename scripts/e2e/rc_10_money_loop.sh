#!/usr/bin/env bash
# RC-10 end to end: the loop from readings to a plan, to moves, to money.
#
#   rc_10_money_loop.sh --part plan OUT [DAYS]     (RC-10.1)
#   rc_10_money_loop.sh --part gap OUT [DAYS]      (RC-10.2)
#   rc_10_money_loop.sh --part twins OUT [COUNT]   (RC-10.2)
#
# plan lets the planner play DAYS (10) of the made-up month twice, once in a plant that its yield table describes and once
# in a plant that makes more product than the table says. Writes to OUT/<triple>/: days-as-told.csv and days-otherwise.csv (one row for
# each midnight: the readings used, what the last moves led it to expect, the plan and the checker's verdict) and moves-as-told.csv and
# moves-otherwise.csv (one row for each move, with the world's answer).
#   It passes if every day has a plan that the checker accepted, every move was applied or refused with a code, no reading contradicts a
#   plan in the first plant, and one does in the second, where it brings a new plan and withdraws the rest of the old one.
#
# gap plays DAYS (30) in seven worlds and splits the difference between the plan and the month into five causes. Writes gap.csv (one row for
# each world, midnight and cause), stocks.csv (what each stock is worth) and deliveries.csv (each delivery as planned and as it came).
#   It passes if the parts add up exactly in every order, every stock has a price, the notes agree with the tanks, and each world shows the
#   cause that was planted in it.
#
# twins lets the planner play COUNT (300) twin worlds whose hidden numbers differ and whose gauges read alike, once with the right table and
# once with a wrong one. Writes twins.csv. It passes if no byte that a seat was sent, and no move, differs in any twin.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
usage() { echo "usage: rc_10_money_loop.sh --part plan|gap|twins OUT [DAYS|COUNT]" >&2; exit 9; }
[ $# -ge 3 ] && [ "$1" = --part ] || usage
part=$2
triple=$(rustc -vV | sed -n 's/^host: //p')
out=$3/$triple
run() { cargo run --locked -q -p forl-world --example "$@"; }
case $part in
  plan)
    number=${4:-10}
    mkdir -p "$out"
    run provisional_planner -- run "$number" 0 > "$out/as-told.txt"
    run provisional_planner -- run "$number" 1000 > "$out/otherwise.txt"
    ;;
  gap)
    number=${4:-30}
    mkdir -p "$out"
    run provisional_money -- gap "$number" > "$out/gap.txt"
    ;;
  twins)
    number=${4:-300}
    mkdir -p "$out"
    # A twin that differs has its rows in the table, so the reader below still says where.
    run provisional_twins -- managed "$number" > "$out/twins.txt" || true
    ;;
  *) usage ;;
esac
exec python3 -I - "$part" "$out" "$number" <<'EOF'
import csv, pathlib, re, sys

part, out, number = sys.argv[1], pathlib.Path(sys.argv[2]), int(sys.argv[3])
problems = []


def tables(name, suffix=""):
    """Cut what a program printed into its files, and read them."""
    found, source = {}, out / f"{name}.txt"
    for line in source.read_text().splitlines():
        if line.startswith("# file "):
            table = line.removeprefix("# file ").removesuffix(".csv")
            found[table] = []
        else:
            found[table].append(line)
    source.unlink()
    for table, lines in found.items():
        (out / f"{table}{suffix}.csv").write_text("\n".join(lines) + "\n")
    return {table: list(csv.DictReader(lines)) for table, lines in found.items()}


def check(where, checks):
    problems.extend(f"{where}: {check}" for check, holds in checks.items() if not holds)


def plan():
    for world in ["as-told", "otherwise"]:
        read = tables(world, f"-{world}")
        midnights, moves = read["days"], read["moves"]
        new = [row for row in midnights if row["made_today"] == "true"]
        told = [row for row in midnights if row["contradicted_tank"]]
        applied = [row for row in moves if row["verdict"] == "applied"]
        refused = [row for row in moves if row["verdict"] in ("refused", "lost")]
        print(f"{world}: {len(midnights)} days, {len(new)} plans, {len(told)} contradicted by a reading; {len(applied)} moves applied, {len(refused)} refused")
        for row in new:
            print(f"  day {row['day']}: plan {row['plan']} for {row['days_planned']} days, {row['certificate']}, {row['withdrawn_days']} days of the old plan withdrawn")
        checks = {
            "a row for every day": [row["day"] for row in midnights] == [str(day) for day in range(number)],
            "a plan for every day": all(row["plan"] != "none" for row in midnights),
            "every new plan accepted": bool(new) and all(row["certificate"].startswith("accepted: gap 0 ") for row in new),
            "nothing rejected": not any(row["certificate"].startswith("rejected") for row in midnights),
            "four readings behind every day": all(len(row["observations"].split()) == 4 for row in midnights),
            "an answer to every move": bool(moves) and len(applied) + len(refused) == len(moves)
            and all(row["verdict"] == "lost" or re.match(r"[0-9]+ ", row["reason"]) for row in refused),
            "contradictions where they belong": bool(told) == (world == "otherwise"),
            "a contradiction brings a new plan": all(row["made_today"] == "true" for row in told),
        }
        if world == "otherwise":
            checks["the rest of the old plan is withdrawn"] = any(int(row["withdrawn_days"]) > 0 for row in told)
        check(world, checks)


def gap():
    read = tables("gap")
    causes = ["price", "yield", "volume", "timing", "quality"]
    worlds = list(dict.fromkeys(row["world"] for row in read["gap"]))
    for world in worlds:
        rows = [row for row in read["gap"] if row["world"] == world]
        last = {row["cause"]: row for row in rows if row["day"] == str(number)}
        total = last["price"]
        share = {cause: int(row["shapley"]) for cause, row in last.items()}
        # Ten thousand million units are a dollar of made-up money.
        cents = lambda units: f"{int(units) / 1e8:+.2f}"
        print(f"{world}: planned {cents(total['planned'])} cents, earned {cents(total['realised'])}, difference {cents(total['gap'])}")
        print("  " + ", ".join(f"{cause} {cents(share[cause])}" + (" (order-dependent)" if last[cause]["note"] else "") for cause in causes))
        stocks = [row for row in read["stocks"] if row["world"] == world]
        deliveries = [row for row in read["deliveries"] if row["world"] == world]
        shows = {
            "as-told": share["price"] == share["quality"] == 0 and abs(int(total["gap"])) * 100 < int(total["planned"]),
            "wrong-table": share["price"] == share["quality"] == 0 and share["yield"] < -abs(share["volume"]) - abs(share["timing"]),
            "another-unit": share["price"] == 0 and share["yield"] > 0 > share["quality"],
            "another-market": share["quality"] == 0 and abs(share["price"]) > 10 * max(abs(share[c]) for c in causes[1:]),
            # Up to day 7 the world without a barge is the usual one.
            "no-barge": share["price"] == share["quality"] == 0
            and (number <= 7 or {row["stock"] for row in deliveries if row["code"] == "702" and int(row["planned_mg"]) < 0} == {"product", "residue"}),
            "late-cargo": share["price"] == share["quality"] == 0
            and any(row["stock"] == "oil" and row["planned_day"] and row["actual_day"] and int(row["actual_day"]) - int(row["planned_day"]) == 2 for row in deliveries),
            "all-at-once": all(share.values()),
        }
        check(world, {
            "a row for every midnight and cause": [(row["day"], row["cause"]) for row in rows] == [(str(day), cause) for day in range(number + 1) for cause in causes],
            # The program stops unless they add up exactly. Here each of them has been rounded.
            "the parts add up": all(
                abs(sum(int(row[split]) for row in rows[k : k + 5]) - int(rows[k]["gap"])) <= 3 for k in range(0, len(rows), 5) for split in ["in_order", "shapley"]
            ),
            "every share within its range": all(int(row["lowest"]) <= int(row[split]) <= int(row["highest"]) for row in rows for split in ["in_order", "shapley"]),
            "a changing sign is marked": all((row["note"] == "order-dependent") == (int(row["lowest"]) < 0 < int(row["highest"])) for row in rows),
            "the notes agree with the tanks": all(int(row["largest_unweighed_mg"]) <= 30 for row in rows),
            "a price for every stock": len(stocks) == 10 and all(row["closing_price"] for row in stocks),
            "deliveries": bool(deliveries),
            "a code only where a lift was refused": all(bool(row["code"]) == (row["refused_day"] == "7") for row in deliveries)
            and (world == "no-barge" or not any(row["code"] for row in deliveries)),
            "the planted cause shows": shows[world],
        })
    check("worlds", {"seven of them": len(worlds) == 7})


def twins():
    rows = tables("twins")["twins"]
    for row in rows:
        print(f"{row['table']} table: {row['twins']} twins, {row['twin']} {row['verdict']}; {row['messages']} messages and lists of moves, {row['bytes']} bytes; {row['hidden_fields_drawn_again']} of {row['hidden_fields']} hidden fields had other values")
    check("twins", {
        "both tables": [row["table"] for row in rows] == ["right", "wrong"],
        "as many as asked": all(row["twins"] == str(number) for row in rows),
        "none differs": all(row["verdict"] == "same" for row in rows),
        "every hidden field drawn again": all(row["hidden_fields_drawn_again"] == row["hidden_fields"] for row in rows),
    })


{"plan": plan, "gap": gap, "twins": twins}[part]()
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
