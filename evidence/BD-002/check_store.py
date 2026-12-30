"""check_store.py STORE OPEN_LIST RESTRICTED_LIST: is every listed file in the store, is its BLAKE3 its own name, and is what is restricted closed to other
accounts? Reads only. The lists are paths below the store, as `forl_archive.py`'s row_objects derives them from the register.

The job declares FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN (919 and exit 2 without). Each file is dropped from the host's memory before it is
hashed, and the last line says how many bytes the host then read from a disk; over a network mount that number is 0. Exits: 0 all well, 8 not."""
import json
import os
import resource
import stat
import subprocess
import sys
import time

budget = {k: os.environ.get("FORL_JOB_" + k) for k in ("CORES", "MEM_GB", "WALL_MIN")}
if not all(budget.values()):
    print(json.dumps({"refused": True, "code": 919, "name": "job_budget_undeclared"}))
    sys.exit(2)
store, lists = sys.argv[1], sys.argv[2:4]
began, bad, total = time.time(), [], 0
for q, listing in enumerate(lists):
    top = os.path.join(store, "quarantine") if q else store
    with open(listing, encoding="utf-8") as f:
        names = f.read().split()
    there = [n for n in names if os.path.isfile(os.path.join(top, n))]
    bad += [f"missing: {n}" for n in sorted(set(names) - set(there))]
    for i in range(0, len(there), 300):
        part = there[i:i + 300]
        paths = [os.path.join(top, n) for n in part]
        for p in paths:
            fd = os.open(p, os.O_RDONLY)
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
            os.close(fd)
        out = subprocess.run(["b3sum", "--num-threads", budget["CORES"], "--no-names", "--", *paths], capture_output=True, text=True, check=True).stdout.split()
        assert len(out) == len(part)
        bad += [f"differs: {n}" for n, h in zip(part, out) if os.path.basename(n) != h]
    total += sum(os.path.getsize(os.path.join(top, n)) for n in there)
    if q:
        for folder, _, files in os.walk(top):
            for p in [folder] + [os.path.join(folder, f) for f in files]:
                if stat.S_IMODE(os.lstat(p).st_mode) & 0o077:
                    bad.append(f"open to others: {os.path.relpath(p, top)}")
    print("  restricted" if q else "  open", "listed", len(names), "present", len(there))
minutes = (time.time() - began) / 60
if minutes > float(budget["WALL_MIN"]):
    bad.append(f"over the declared time: {minutes:.1f} minutes")
print("  bytes", total, "| problems", len(bad), bad[:5])
used = resource.getrusage(resource.RUSAGE_CHILDREN)
print(f"  budget {budget['CORES']} cores, {budget['MEM_GB']} GB, {budget['WALL_MIN']} min; took {minutes:.1f} min, {used.ru_maxrss / 1048576:.2f} GB;",
      f"read from a disk of this host: {used.ru_inblock * 512} bytes")
sys.exit(8 if bad else 0)
