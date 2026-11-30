#!/usr/bin/env python3
"""Check that each “…” plan quote in the Plan-quote column of X2_codex.md occurs in the plan, the spine or a cited log.
Usage: python3 x2_quotecheck.py [first-last]"""
import re, sys, pathlib, unicodedata
lo, hi = (map(int, sys.argv[1].split("-")) if len(sys.argv) > 1 else (1, 10**9))
norm = lambda s: re.sub(r"\s+", " ", unicodedata.normalize("NFKC", s).replace("\\|", "|").replace("**", "").replace("`", "")).strip()
corpus = norm(pathlib.Path("../../COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md").read_text() + " " +
              pathlib.Path("../PLAN_SPINE.md").read_text() + " " +
              " ".join(p.read_text() for p in pathlib.Path("logs").glob("P*_rulings_*.md")) + " " +
              pathlib.Path("logs/P1_lead_decisions.md").read_text())
tot = miss = 0; out = []
for l in open("logs/X2_codex.md"):
    m = re.match(r"^\| (\d+) \|", l)
    if not m or not (lo <= int(m.group(1)) <= hi): continue
    cells = re.split(r"(?<!\\)\|", l.strip().strip("|"))
    if len(cells) < 7: continue
    for q in re.findall(r"“([^”]{12,})”", cells[6]):
        tot += 1; nq = norm(q).rstrip(".,;:")
        if nq in corpus: continue
        parts = [p for p in re.split(r"\s*(?:…|\.\.\.)\s*", nq) if len(p) >= 12]
        if parts and all(p in corpus for p in parts): continue
        miss += 1; out.append((m.group(1), cells[1].strip(), q[:140]))
print(f"quotes {tot} not found verbatim {miss}")
for o in out: print(*o, sep=" | ")
