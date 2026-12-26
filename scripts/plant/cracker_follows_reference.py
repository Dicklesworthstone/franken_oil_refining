#!/usr/bin/env python3
"""Set four factors on each run of the cracker in Burgas and foretell the other 34 (RC-33.22). Writes
tests/fixtures/plant/cracker_follows_reference.tsv.

    python3 scripts/plant/cracker_follows_reference.py [--check | --score]

It uses the riser, the regenerator and the figures of cracker_runs_reference.py, without FORL. A run sets the activity, a factor on the rate of
gas oil to gas, the extra coke and one factor on all heats of cracking, so that its conversion, gasoline, coke and catalyst to oil are the
plant's. Then the activity follows the feed by the authors' laboratory law, and nothing else changes.

The table has a row for each pair, with the setting run in `set_by`. `activity` is the one used for the run that is foretold.
`--check` compares with the table, `--score` prints the verdict and the variants, and without either the table is written.
"""
import sys

import numpy as np

import cracker_runs_reference as runs
from gaps import greatest

PATH = runs.PLANT / "cracker_follows_reference.tsv"
COLUMNS = ("set_by", "run", "activity", "gas_factor", "extra_coke", "heat_factor", "dry_o2", "catalyst_to_oil", "bed_k", "conversion", "gasoline", "gas", "coke")
RUN = np.arange(runs.INSIDE)
JUDGED = ("conversion", "gasoline", "coke", "bed")


def set_on(gas=True, heat=True):
    """Activity, gas factor, extra coke and heat factor of each run. Without `gas` the gasoline is not met, without `heat` the catalyst is not."""
    alone = runs.regenerator_alone()[RUN]
    start = [0.3, 1.5] + [2.0] * gas + ([2.0] if heat else [5.0, 1100.0])

    def residual(x, c):
        rest = list(x[2:])
        g = rest.pop(0) if gas else 1.0
        h, ratio, bed = (rest[0], runs.RATIO[c], alone[c]) if heat else (1.0, *rest)
        y = runs.riser(c, ratio, bed, x[0], x[1], h, g)
        out = runs.misses(c, y)
        if gas:
            out.append(y[1] - runs.TRUTH["gasoline"][c] / 100)
        if not heat:
            out.append(runs.heat(c, ratio, bed, runs.TRUTH["coke"][c] / 100, runs.HYDROGEN[c], runs.DRY[c]))
        return np.stack(out)

    x = runs.newton(residual, start, runs.INSIDE, strict=False)
    one = np.ones(runs.INSIDE)
    return np.stack([x[0], x[2] if gas else one, x[1], x[2 + gas] if heat else one])


def foretell(told, factors, hydrogen, dry):
    """What the model says about the runs `told`, each with its own column of factors."""

    def outcome(x, c):
        activity, gas, coke, heat = factors[:, c]
        return runs.riser(told[c], x[0], x[1], activity, coke, heat, gas)

    def residual(x, c):
        y = outcome(x, c)
        return np.stack([(y[4] - runs.OUTLET[told[c]]) / 100, runs.heat(told[c], x[0], x[1], y[3], hydrogen[c], dry[c])])

    x = runs.newton(residual, [8.0, 960.0], len(told), strict=False)
    return runs.result(outcome(x, np.arange(len(told))), x[1], x[0])


def laboratory():
    """The authors' laboratory conversion of each run's feed, as a share."""
    odds = runs.odds()
    return odds / (1 + odds)


def with_feed(factors, setting, told):
    odds = runs.odds()
    scaled = factors[:, setting].copy()
    scaled[0] *= odds[told] / odds[setting]
    return scaled


def rivals(setting, told):
    plain = {q: runs.TRUTH[q][setting] for q in runs.TRUTH}
    lab = laboratory()
    knows = {q: v * (1 if q == "bed" else lab[told] / lab[setting]) for q, v in plain.items()}
    return plain, knows


def typical(found, told, keep=slice(None)):
    return {q: runs.rms((found[q] - runs.TRUTH[q][told])[keep]) for q in runs.TRUTH}


def show(name, found, setting, told, keep=None):
    keep = np.ones(len(told), bool) if keep is None else keep
    lost = int(np.isnan(found["bed"][keep]).sum())
    three = [typical(f, told, keep & ~np.isnan(found["bed"])) for f in (found, *rivals(setting, told))]
    print(f"{name} ({keep.sum()} pairs, {lost} without an answer):")
    for q in runs.TRUTH:
        model, plain, knows = (t[q] for t in three)
        print(f"   {q:<11}{model:8.3f}  copy {plain:7.3f}  copy that knows the feed {knows:7.3f}  {'better than both' if model < min(plain, knows) else 'NOT better'}")


def pairs():
    setting, told = (v.ravel() for v in np.meshgrid(RUN, RUN, indexing="ij"))
    return setting[setting != told], told[setting != told]


def rows():
    setting, told = pairs()
    factors = with_feed(set_on(), setting, told)
    found = foretell(told, factors, runs.HYDROGEN[setting], runs.DRY[setting])
    for i, (s, t) in enumerate(zip(setting, told)):
        yield s + 1, t + 1, *factors[:, i], runs.DRY[s], *(found[q][i] for q in ("ratio", "bed", "conversion", "gasoline", "gas", "coke"))


def score():
    setting, told = pairs()
    hydrogen, dry = runs.HYDROGEN[setting], runs.DRY[setting]
    factors = set_on()
    print("part 1: the factors that a run sets, lowest, mean and highest")
    for name, v in zip(("activity", "gas", "extra coke", "heat"), factors):
        print(f"   {name:<11}{np.nanmin(v):.3f} {np.nanmean(v):.3f} {np.nanmax(v):.3f}")
    print(f"   runs without four factors above zero: {[int(r) + 1 for r in RUN if not (factors[:, r] > 0).all()]}")
    judged = foretell(told, with_feed(factors, setting, told), hydrogen, dry)
    show("parts 2 to 5, judged", judged, setting, told)
    beaten = {}
    for q in runs.TRUTH:
        wins = 0
        for s in RUN:
            mine = setting == s
            model, plain, knows = (typical(f, told, mine)[q] for f in (judged, *rivals(setting, told)))
            wins += bool(model < min(plain, knows))
        beaten[q] = wins
    print(f"part 7: setting runs that beat both rivals on their own pairs, of {runs.INSIDE}: {beaten}")
    show("variant, only the earlier run sets", judged, setting, told, setting < told)
    show("variant, the same catalyst", judged, setting, told, (setting < 9) == (told < 9))
    show("variant, set by the run before", judged, setting, told, told == setting + 1)
    show("variant, without the law for the feed", foretell(told, factors[:, setting], hydrogen, dry), setting, told)
    show("variant, coke's hydrogen of the day", foretell(told, with_feed(factors, setting, told), runs.HYDROGEN[told], dry), setting, told)
    show("variant, no factor on gas", foretell(told, with_feed(set_on(gas=False), setting, told), hydrogen, dry), setting, told)
    show("variant, no factor on heat", foretell(told, with_feed(set_on(heat=False), setting, told), hydrogen, dry), setting, told)
    for target, when in enumerate(runs.OTHERS, runs.INSIDE):
        one = np.full(runs.INSIDE, target)
        show(f"part 8: {when} from each of the 35", foretell(one, with_feed(factors, RUN, one), runs.HYDROGEN[RUN], runs.DRY[RUN]), RUN, one)


if __name__ == "__main__":
    if "--score" in sys.argv[1:]:
        score()
        sys.exit()
    found = list(rows())
    if "--check" in sys.argv[1:]:
        kept = [line.split("\t") for line in PATH.read_text(encoding="utf-8").splitlines()[1:]]
        assert [k[:2] for k in kept] == [[str(v) for v in r[:2]] for r in found]
        worst = greatest(abs(a - float(b)) for new, old in zip(found, kept) for a, b in zip(new[2:], old[2:]))
        print(f"{len(found)} rows, largest difference {worst:.1e}")
        sys.exit(1 if not worst <= 2e-5 else 0)
    lines = ["\t".join(COLUMNS)] + ["\t".join([str(v) for v in r[:2]] + [f"{v:.5f}" for v in r[2:]]) for r in found]
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(found)} rows")
