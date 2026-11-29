#!/usr/bin/env python3
"""Group the open P3 request rows by ruler group, using the first ref in each row's Ref column.
Usage: python3 p3r_groups.py   (prints counts; writes p3r_groups.json)"""
import re, json, pathlib
S = json.load(open("slices_p3.json"))
G = {"R1": ["C01_xtask", "C02_s0_core", "C03_vv_verify", "C04_unitops_flowsheet", "C05_materials_integrity"],
     "R2": ["C06_world_truth", "C07_gym", "C08_arena_baselines", "C09_ingest_public", "C10_market_recon", "C11_archetype_claims"],
     "R3": ["C12_plan_opt_rules", "C13_treasury_capital_workforce", "C14_surfaces", "C15_authority_workers", "C16_graph_hygiene_epics"]}
owner = {}
for g, sl in G.items():
    for s in sl:
        for r in S[s]["refs"]:
            owner[r] = g
L = pathlib.Path("logs/P3_requests.md").read_text().splitlines()
out = {g: [] for g in G}; out["unmapped"] = []
for n, l in enumerate(L, 1):
    if not l.startswith("| ") or re.match(r"^\| (From|---)", l):
        continue
    if "APPLIED" in l or "REJECTED" in l:
        continue
    cells = [c.strip() for c in l.strip().strip("|").split("|")]
    refs = re.findall(r"(?:BD-\d+(?:\.\d+)?|WP-[A-Z0-9]+(?:-[A-Z0-9]+)*|PHASE-[A-Z0-9-]+|PLAN-FORL)", cells[1] if len(cells) > 1 else "")
    g = next((owner[r] for r in refs if r in owner), None)
    if g is None:
        base = next((re.sub(r"\.\d+$", "", r) for r in refs if re.sub(r"\.\d+$", "", r) in owner), None)
        g = owner.get(base) if base else None
    out[g or "unmapped"].append({"line": n, "refs": refs})
json.dump({"groups": G, "rows": out}, open("p3r_groups.json", "w"), indent=1)
for g, v in out.items():
    print(g, len(v), [x["refs"][:2] for x in v][:6] if g == "unmapped" else "")
