#!/usr/bin/env python3
"""Classify the X2 plan quotes that are not verbatim in the plan: near-verbatim in the plan, found in a bead, or unsupported."""
import re, json, pathlib, unicodedata, subprocess, sys
norm = lambda s: re.sub(r"\s+", " ", unicodedata.normalize("NFKC", s).replace("\\|", "|").replace("**", "").replace("`", "")
                        .replace("’", "'").replace("‘", "'").replace("“", '"').replace("”", '"')).strip().lower()
plan = norm(pathlib.Path("../../COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md").read_text() + " " + pathlib.Path("../PLAN_SPINE.md").read_text()
            + " " + " ".join(p.read_text() for p in pathlib.Path("logs").glob("*_rulings_*.md")) + " " + pathlib.Path("logs/P1_lead_decisions.md").read_text())
snap = json.load(open(sys.argv[1]))
beads = norm(" ".join((x.get("description") or "") for x in snap.values()))
words = lambda s: re.findall(r"[\w§≥≤≡→′]+", s)
def shingle(s, corpus, k=4):
    w = words(s)
    if len(w) < k: return 1.0 if " ".join(w) in corpus else 0.0
    sh = [" ".join(w[i:i + k]) for i in range(len(w) - k + 1)]
    cw = " ".join(words(corpus))
    return sum(1 for x in sh if x in cw) / len(sh)
res = subprocess.run(["python3", "x2_quotecheck.py"], capture_output=True, text=True).stdout.splitlines()[1:]
cls = {"plan~": [], "bead": [], "weak": []}
for line in res:
    n, ref, q = line.split(" | ", 2); nq = norm(q.rstrip("."))
    sp = shingle(nq, plan)
    if sp >= 0.75: cls["plan~"].append((n, ref, round(sp, 2)))
    elif nq[:60] in beads or shingle(nq, beads) >= 0.75: cls["bead"].append((n, ref, round(sp, 2)))
    else: cls["weak"].append((n, ref, round(sp, 2), q[:120]))
for k, v in cls.items(): print(k, len(v))
for w in cls["weak"]: print("WEAK", *w, sep=" | ")
