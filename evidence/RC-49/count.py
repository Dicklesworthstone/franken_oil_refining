"""count.py SET_FOLDER: counts RC-49's declared set once more, without the program that played it. Written before the set had ended.
Reads fixed.json, set.jsonl and agent-N.jsonl. Prints for each month what the agent and its rival earned and what the agent did, then the mean lead with its 95% interval (Student's t)."""
import collections, json, math, pathlib, sys

# Two-sided 95% points of Student's t for 1 to 30 degrees of freedom.
T95 = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042]
folder = pathlib.Path(sys.argv[1])
fixed = json.loads((folder / "fixed.json").read_text(encoding="utf-8"))
lines = [json.loads(line) for line in (folder / "set.jsonl").read_text(encoding="utf-8").splitlines()]
earned = collections.defaultdict(dict)
for line in lines:
    if "manager" in line:
        assert line["month"] not in earned[line["manager"]], "a month was played twice"
        assert line["missing_nmol"] == line["missing_j"] == 0, "atoms or joules are missing"
        assert line["earned_usd"] <= line["most_usd"], "more than the ceiling"
        earned[line["manager"]][line["month"]] = line["earned_usd"]
months = range(1, fixed["months"] + 1)
assert all(sorted(of) == list(months) for of in earned.values()), "a month is missing"


def did(month):
    calls, wrong, end = collections.Counter(), 0, {}
    for line in (folder / f"agent-{month}.jsonl").read_text(encoding="utf-8").splitlines():
        if not line.startswith("{"):
            continue
        line = json.loads(line)
        if line.get("type") == "result":
            end = line
        content = (line.get("message") or {}).get("content")
        for part in content if isinstance(content, list) else []:
            if part["type"] == "tool_use":
                calls[part["name"].split("__")[-1]] += 1
            if part["type"] == "tool_result":
                wrong += bool(part.get("is_error"))
    return {**calls, "answered with an error": wrong, "ended": end.get("subtype"), "cost_usd": round(end.get("total_cost_usd", 0), 3), "model": sorted((end.get("modelUsage") or {}))}


for month in months:
    print(json.dumps({"month": month, "agent": earned["you"][month], "rival": earned[fixed["rival"]][month], **did(month)}))
for rival in earned:
    if rival != "you":
        lead = [earned["you"][m] - earned[rival][m] for m in months]
        n, mean = len(lead), sum(lead) / len(lead)
        half = T95[n - 2] * math.sqrt(sum((x - mean) ** 2 for x in lead) / (n - 1) / n)
        own = {"beside": rival, "declared": rival == fixed["rival"], "mean_lead_usd": round(mean), "give_or_take_usd": round(half), "months_ahead": sum(x > 0 for x in lead)}
        said = next(line for line in lines if line.get("beside") == rival)
        own["agrees_with_the_program"] = abs(said["more_usd"] - mean) <= 1 and abs(said["give_or_take_usd"] - half) <= 1 + half / 1000
        print(json.dumps(own))
