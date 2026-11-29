"""Export the plan's §72 bead graph (gen_partXI/beads_*.txt) to JSON for br import.

Usage: python3 -I export_beads.py <gen_partXI dir> <out.json>
Mirrors gen.py's parser (WP header '# WP-…', bead '@ key | pri | deps | logs | k=v…', 'T', 'A', optional O/C/I/P lines)
and renders ⟦key⟧ references as 'BD-nnn' so every exported text is self-standing.
"""
import json, pathlib, re, sys

D = pathlib.Path(sys.argv[1]); OUT = pathlib.Path(sys.argv[2])
ORD = {"WK0": 0, "M0": 1, "M1": 2, "M2": 3, "M2-PILOT": 3, "M2-PUBLIC": 3, "M3": 4, "M4": 5, "M5": 6, "M6": 7}
wps, beads = [], []
cur = None
for fname in ["beads_a.txt", "beads_b.txt", "beads_c.txt"]:
    lines = (D / fname).read_text().split("\n")
    i = 0
    while i < len(lines):
        ln = lines[i]
        if ln.startswith("# WP-"):
            wid, phase, name, code, crates, gates, home = [p.strip() for p in ln[2:].split("|")]
            cur = dict(id=wid, phase=phase, name=name, codenames=code, crates=crates, gates=gates, home=home, beads=[])
            wps.append(cur)
        elif ln.startswith("@ "):
            parts = [p.strip() for p in ln[2:].split("|")]
            key, pri, deps, logs = parts[:4]
            flags = parts[4] if len(parts) > 4 else ""
            t, a = lines[i + 1], lines[i + 2]
            assert t.startswith("T ") and a.startswith("A "), key
            fl = dict(f.split("=", 1) for f in flags.split()) if flags else {}
            b = dict(key=key, pri=int(pri), deps=[] if deps == "-" else deps.split(), logs=logs.split(),
                     title=t[2:].strip(), acc=a[2:].strip(), ex=fl.get("ex"), cond=fl.get("cond"), xv=fl.get("xv"),
                     exit=fl.get("exit"), n=int(fl["id"]), obs=[], trig=None, inputs=[], wp=cur["id"], phase=cur["phase"],
                     gates=fl["gate"].split(",") if fl.get("gate") else [],
                     kills=fl["kill"].split(",") if "kill" in fl else [], index_verdict=None)
            j = i + 3
            while j < len(lines) and lines[j][:2] in ("O ", "C ", "I ", "P "):
                s = lines[j]
                if s.startswith("O "): b["obs"] = s[2:].split()
                elif s.startswith("P "): b["inputs"].extend(s[2:].split())
                elif s.startswith("I "): b["index_verdict"] = s[2:].strip()
                else:
                    pr, _, by = s[2:].partition("|"); b["trig"] = (pr.split(), by.strip())
                j += 1
            beads.append(b); cur["beads"].append(key)
            i = j - 1
        i += 1

idx = {b["key"]: b for b in beads}
bd = lambda k: f"BD-{idx[k]['n']:03d}"
REF = re.compile(r"⟦([a-z0-9_]+)⟧")
sub = lambda s: REF.sub(lambda m: bd(m.group(1)) if m.group(1) in idx else m.group(0), s)
out_beads = []
for b in beads:
    out_beads.append(dict(
        bd=bd(b["key"]), key=b["key"], wp=b["wp"], phase=b["phase"], pri=b["pri"],
        title=sub(b["title"]), acceptance=sub(b["acc"]), logs=b["logs"], exempt=b["ex"], cond=b["cond"],
        exit=b["exit"], exit_verdict=b["xv"], gates=b["gates"], kills=b["kills"], index_verdict=b["index_verdict"],
        deps=[bd(d) for d in b["deps"]], observed=[bd(o) for o in b["obs"]], inputs=[bd(p) for p in b["inputs"]],
        trigger=None if not b["trig"] else dict(producers=[bd(p) for p in b["trig"][0]], by=b["trig"][1])))
for w in wps:
    w["beads"] = [bd(k) for k in w["beads"]]
OUT.write_text(json.dumps(dict(wps=wps, beads=out_beads), indent=1, ensure_ascii=False))
ne = sum(len(b["deps"]) for b in out_beads)
print(f"wps {len(wps)} beads {len(out_beads)} dep_edges {ne} observed {sum(len(b['observed']) for b in out_beads)} "
      f"gated {sum(1 for b in out_beads if b['gates'])} kill_deciders {sum(1 for b in out_beads if b['kills'])}")
