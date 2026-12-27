#!/usr/bin/env python3
"""RC-49 end to end: a player that speaks only the Model Context Protocol runs the refinery from crude.

    rc_49_mcp.py OUT [DAYS] [PROGRAM ARGUMENTS...]

Builds the example `refinery_month`, or takes the PROGRAM that is named, with what belongs in front of its command. The player below plays month 1 for DAYS
(10) through `scripts/play/refinery_mcp.py`: from the second morning on it runs the setting that is worth most at the day's prices, and it sells what the jetty takes. On some
mornings it first sends orders that cannot be. Then the orders that counted go to the game itself over two pipes, and a sealed month is played with the
older way of the protocol. Writes what was said to OUT/<triple>/.
  It passes if both ways end in the same world, no wrong order left a trace, every atom and joule is there, the sealed month's secret makes the commitment
that was shown before it, and the server ends when nobody speaks any more.

Exit 0 if it passes, 8 if not."""

import json
import pathlib
import platform
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/play"))
from test_refinery_mcp import Client  # noqa: E402

USUAL = "1000/1000/1000"
TRIED = [USUAL, "1100/1000/1000", "1000/950/1000", "1150/960/1000", "1000/800/1000"]
# None of these may let a day begin. The second is right but for one ton too much.
WRONG = [{"sell": {"petrol": 100}}, {"sell": {"diesel": 1, "gasoline": 10**7}}, {"run": "1000/800/1000", "sell": {"diesel": 100}}, {"run": "done"}, {"day": 99}]


def built():
    command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=refinery_month"]
    said = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
    return [next(item["executable"] for item in map(json.loads, said) if item.get("executable"))]


def main():
    if len(sys.argv) < 2:
        print("usage: rc_49_mcp.py OUT [DAYS] [PROGRAM ARGUMENTS...]", file=sys.stderr)
        return 9
    days, program = int((sys.argv[2:3] or ["10"])[0]), sys.argv[3:] or built()
    out = pathlib.Path(sys.argv[1], f"{platform.machine()}-{platform.system().lower()}")
    out.mkdir(parents=True, exist_ok=True)
    said, checks = [], {}

    def tool(client, name, **given):
        wrong, told = client.tool(name, **given)
        said.append({"tool": name, "given": given, "wrong": wrong, "told": told})
        return wrong, told

    def begin(client, **given):
        wrong, told = tool(client, "refinery_begin", **given)
        if wrong:
            sys.exit(f"no month begins: {told['error']}")
        return told

    client = Client(program)
    begun = begin(client, number=1, days=days)
    month, told, orders, refusals = begun["month"], begun, [], []
    tried = [hour for settings in (TRIED[:3], TRIED[3:]) for hour in tool(client, "refinery_try", month=month, settings=settings)[1]["hours"]]
    makes = {hour["setting"]: hour["tons_an_hour"] for hour in tried if "refused" not in hour}
    while "over" not in told:
        morning = told["morning"]
        if morning["day"] % 3 == 1:
            refusals += [tool(client, "refinery_day", **{"month": month, "day": morning["day"]} | wrong) for wrong in WRONG]
        price, held = morning["usd_a_ton"], morning["tank_tons"]
        best = max(makes, key=lambda setting: sum(tons * price[name] for name, tons in makes[setting].items()))
        sell = {name: int(min(held[name], begun["jetty_tons_a_day"][name])) for name in makes[USUAL]}
        # On the first morning it only asked, and that may change nothing.
        run = {"run": best} if morning["day"] and best != morning["set"] else {}
        wrong, told = tool(client, "refinery_day", month=month, day=morning["day"], sell=sell, **run)
        if wrong:
            print("the player's own orders were refused:", told["error"])
            return 8
        orders += [*(f"run {best}" for _ in run), *(f"sell {name} {tons}" for name, tons in sell.items() if tons), "done"]
    ended = client.end()

    # The orders that counted, over pipes.
    with (out / "stderr.txt").open("w") as errors:
        done = subprocess.run([*program, "play", "1", str(days)], input="".join(f"{line}\n" for line in orders), stdout=subprocess.PIPE, stderr=errors, text=True, check=True)
    lines = [json.loads(line) for line in done.stdout.splitlines() if line.startswith("{")]
    pipes = {line["manager"]: line for line in lines if "manager" in line}

    # A sealed month settles its own hours, so kept ones are of no use to it.
    place = program.index("--hours") if "--hours" in program else len(program)
    whole = program[:place] + program[place + 2 :]
    older = Client(whole, modern=False)
    older.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "rc_49", "version": "0"}})
    older.send('{"jsonrpc":"2.0","method":"notifications/initialized"}')
    sealed = begin(older, number=1, days=1, sealed=True)
    _, end = tool(older, "refinery_day", month=sealed["month"], day=0)
    older_ended = older.end()
    checked = subprocess.run([*program, "sealed", "check", str(end.get("secret"))], stdout=subprocess.PIPE, text=True).stdout

    (out / "said.jsonl").write_text("".join(json.dumps(line) + "\n" for line in said), encoding="utf-8")
    (out / "orders.txt").write_text("".join(f"{line}\n" for line in orders), encoding="utf-8")
    checks = {
        "the same orders end in the same world, line for line": told["you"] == pipes.pop("you"),
        "so do the others": told["others"] == list(pipes.values()),
        "no wrong order let a day begin": bool(refusals) and all(wrong and "has not begun" in what["error"] or "no setting" in what.get("error", "") for wrong, what in refusals),
        "the refinery says why it cannot": any("run 1000/800/1000: " in what["error"] for _, what in refusals),
        "no atom and no joule is missing": all(line["missing_nmol"] == line["missing_j"] == 0 for line in [told["you"], *told["others"]]),
        "the result says that it is synthetic": told["lane"] == "synthetic" and told["gate_eligible"] is False,
        "the sealed month's secret makes its commitment": sealed["commitment"] in checked,
        "the server ends with its player": ended == older_ended == (0, b""),
    }
    print(f"{days} days, {len(orders)} orders, {len(refusals)} refused: {told['you']['earned_usd']} dollars, world {told['you']['world'][:16]}")
    print("the others:", json.dumps({line["manager"]: line["earned_usd"] for line in told["others"]}))
    problems = [check for check, holds in checks.items() if not holds]
    print(f"{len(checks)} checks, problems: " + ("none" if not problems else "; ".join(problems)))
    return 8 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
