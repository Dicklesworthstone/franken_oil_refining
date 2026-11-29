#!/usr/bin/env python3
"""Rename the absorbed §60.9 subcase spellings in br bead text to their canonical keys.
The code and exit are unchanged (both are 715).

  python3 rename_keys.py <snapshot.json> [--apply]

Only description and acceptance_criteria are touched. Each write uses --if-unchanged with the snapshot's updated_at, so
a bead edited since the snapshot is skipped and reported instead of overwritten."""
import json, os, pathlib, re, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
ENV = {**os.environ, "RUST_LOG": "error"}
REN = [(re.compile(r"\boc_undeclared\b"), "operating_characteristic_undeclared"),
       (re.compile(r"\bstudy_value_undeclared\b"), "study_parameter_undeclared")]
snap = json.loads(pathlib.Path(sys.argv[1]).read_text())
apply = "--apply" in sys.argv
out = HERE / "desc_lead"
done = skipped = 0
for x in snap.values():
    d0, a0 = x.get("description") or "", x.get("acceptance_criteria") or ""
    d1, a1 = d0, a0
    for p, r in REN:
        d1, a1 = p.sub(r, d1), p.sub(r, a1)
    if (d1, a1) == (d0, a0):
        continue
    ref = x.get("external_ref") or x["id"]
    if not apply:
        print("would change", ref); continue
    f = out / f"{ref}.md"; f.write_text(d1)
    cmd = ["br", "update", x["id"], "--description-file", str(f), "--if-unchanged", x["updated_at"], "--lock-timeout", "60000"]
    if a1 != a0:
        cmd += ["--acceptance-criteria", a1]
    p = subprocess.run(cmd, capture_output=True, text=True, env=ENV, cwd=ROOT)
    if p.returncode == 0:
        done += 1
    else:
        skipped += 1; print("SKIP", ref, p.stderr.strip()[-200:])
print(f"changed={done} skipped={skipped}")
