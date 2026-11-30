#!/usr/bin/env python3
"""Flag original description lines that have no close successor in the current bead text.
Usage: python3 x2_lossscan.py <old_snapshot> <new_snapshot> [first#-last# of X2 findings]"""
import json, re, sys, difflib
a = json.load(open(f"snapshots/{sys.argv[1]}.json")); b = json.load(open(f"snapshots/{sys.argv[2]}.json"))
lo, hi = (map(int, sys.argv[3].split("-")) if len(sys.argv) > 3 else (1, 10**9))
ref = {i: (x.get("external_ref") or i) for i, x in b.items()}
refs = set()
for l in open("logs/X2_applied.md"):
    m = re.match(r"^\| (\d+)[^|]*\| ([^|]+?) \|", l)
    if m and lo <= int(m.group(1)) <= hi: refs.add(m.group(2).strip())
flag = []
for i, x in b.items():
    if ref[i] not in refs or i not in a: continue
    newl = [l.strip() for l in (x["description"] or "").split("\n") if l.strip()]
    news = set(newl); newtxt = " ".join(newl)
    for l in (l.strip() for l in (a[i]["description"] or "").split("\n") if l.strip()):
        if l in news or len(l) < 25: continue
        # content kept if most of its words survive somewhere nearby, or a close line exists
        best = max((difflib.SequenceMatcher(None, l, n).quick_ratio() for n in newl), default=0)
        words = [w for w in re.findall(r"\w{4,}", l)]
        kept = sum(1 for w in words if w in newtxt) / max(1, len(words))
        if best < 0.6 and kept < 0.8: flag.append((ref[i], round(best, 2), round(kept, 2), l[:150]))
print("beads", len(refs), "flagged lines", len(flag))
for f in flag[:25]: print(*f, sep=" | ")
