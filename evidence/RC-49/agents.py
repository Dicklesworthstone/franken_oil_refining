"""What the ten agents of RC-49's declared set said and ordered, and whether that is what the set counted.

agents.py tidy SET_FOLDER                     agent-N.jsonl to one line for each thing that an agent said, tried or ordered; nothing about the machine or the account
agents.py replay AGENTS SET_JSONL GAME...     plays each month again with the orders that counted, on the seed that the set gave away at its end, over two pipes and without
                                              the server, and holds the money and the world's digest against what the set said"""
import collections, concurrent.futures, json, pathlib, subprocess, sys


def tidy(folder):
    for month in range(1, 1 + len(list(folder.glob("agent-*.jsonl")))):
        asked = {}
        for line in (folder / f"agent-{month}.jsonl").read_text(encoding="utf-8").splitlines():
            line = json.loads(line) if line.startswith("{") else {}
            limit = line.get("rate_limit_info") or {}
            if limit.get("status") == "rejected":
                yield {"month": month, "nobody sat down": "the account of this agent had used up its " + limit["rateLimitType"].replace("_", " ") + " limit"}
            content = (line.get("message") or {}).get("content")
            for part in content if isinstance(content, list) else []:
                if part["type"] == "text" and (line["message"].get("model") != "<synthetic>"):
                    yield {"month": month, "says": part["text"]}
                if part["type"] == "tool_use":
                    asked[part["id"]] = {"tool": part["name"].split("__")[-1], "given": {k: v for k, v in part["input"].items() if k != "month"}}
                if part["type"] == "tool_result":
                    told = part.get("content")
                    told = told if isinstance(told, str) else "".join(piece.get("text", "") for piece in told)
                    yield {"month": month, **asked[part["tool_use_id"]], **({"refused": told} if part.get("is_error") else {})}


def replay(month, seed, days, orders, game):
    done = subprocess.run([*game, "play", seed, str(days), "alone"], input=orders, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, check=True)
    lines = [json.loads(line) for line in done.stdout.splitlines() if line.startswith("{")]
    return month, next(line for line in lines if line.get("manager") == "you"), [line for line in lines if "error" in line]


def main():
    if sys.argv[1] == "tidy":
        for line in tidy(pathlib.Path(sys.argv[2])):
            print(json.dumps(line, ensure_ascii=False))
        return 0
    said = [json.loads(line) for line in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines()]
    counted = [json.loads(line) for line in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines()]
    days, seeds = counted[0]["days"], next(line["seeds"] for line in counted if "seeds" in line)
    orders = collections.defaultdict(str)
    for line in said:
        if line.get("tool") == "refinery_day" and "refused" not in line:
            given = line["given"]
            orders[line["month"]] += f"run {given['run']}\n" if "run" in given else ""
            orders[line["month"]] += "".join(f"sell {name} {tons}\n" for name, tons in given.get("sell", {}).items()) + "done\n"
    wrong = 0
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for month, again, errors in pool.map(lambda month: replay(month, seeds[month - 1], days, orders[month], sys.argv[4:]), range(1, len(seeds) + 1)):
            first = next(line for line in counted if line.get("manager") == "you" and line["month"] == month)
            apart = [name for name in first if name not in ("month", "most_usd", "luck_usd") and first[name] != again.get(name)]
            wrong += bool(apart or errors)
            print(f"month {month}: {orders[month].count('done')} mornings ordered, {again['earned_usd']} dollars, world {again['world'][:16]}, " + (f"differs in {apart} {errors[:1]}" if apart or errors else "the same as in the set"), flush=True)
    print(len(seeds), "months,", wrong, "differ")
    return 8 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
