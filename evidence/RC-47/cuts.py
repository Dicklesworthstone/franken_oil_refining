"""cuts.py: which of the seven misses of a cargo moves its price, in the 200 cargos of each trial. Least squares on what a cargo is worth beyond its papers. Needs numpy."""
import json
import math
import pathlib

import numpy as np

NAMES = ["below 100 C", "100 to 180 C", "180 to 240 C", "240 to 360 C", "360 to 540 C", "above 540 C", "sulfur"]
here = pathlib.Path(__file__).resolve().parent
for file in ("first_trial.jsonl", "second_trial.jsonl"):
    rows = [json.loads(line) for line in (here / file).read_text(encoding="utf-8").splitlines() if line.startswith('{"parcel"')]
    both = [row for row in rows if isinstance(row["worth"], float) and isinstance(row["paper"], float)]
    misses = np.array([row["misses"] for row in both])
    more = np.array([row["worth"] - row["paper"] for row in both])
    fit, *_ = np.linalg.lstsq(np.c_[np.ones(len(more)), misses], more, rcond=None)
    print(f"{file}: {len(both)} cargos of {len(rows)} have both prices")
    for k, name in enumerate(NAMES):
        alone = np.corrcoef(misses[:, k], more)[0, 1] ** 2
        print(f"  {name:13} accounts for {100 * alone:4.1f} in 100, a tenth more brings {fit[k + 1] * math.log(1.1):+.3f} dollars a barrel")
