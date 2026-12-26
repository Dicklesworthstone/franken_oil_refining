"""A tower that draws its own air, all unknowns at once: cold water, evaporated water and the flow of the air, by Newton's method in arrays.
For each kilogram of water that comes. Poppe's equations come from the second calculation of RC-33.34 (cooling_tower_reference.climb).
Run alone it repeats the made-up cases of draught80.py and compares. Usage: great80.py SCRIPTS [OLD_TABLE]"""
import re
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, sys.argv[1])
import cooling_tower_reference as ct

GAS, G = 8.31446261815324, 9.80665


def heavy(t, w, p):
    """kg/m3 of moist air for one kilogram of dry air and w of water. Vapor counts up to what the air can hold, mist with its weight only."""
    vapor = np.minimum(w, ct.full(t, p))
    return p * (1 + w) / (GAS * t * (1 / ct.AIR + vapor / ct.WATER))


class Tower:
    """height, m; resistance, -; load: water over the shell's area, kg/(s m2); law: transfer number = law[0] x (air/water)^law[1]. Numbers or arrays."""

    def __init__(self, height, resistance, load, law, p):
        self.height, self.resistance, self.load, self.law, self.p = height, resistance, load, law, p

    def miss(self, x, joule, air_k, w_in, steps):
        cold, lost, ratio = x
        one = np.ones_like(cold)
        number = self.law[0] * ratio ** self.law[1]
        w, _, top = ct.climb(cold, lost, one, air_k, w_in, ratio, number / ratio, self.p, True, False, steps)
        gone = ratio * (w - w_in)
        # The condenser warmed all of the water that comes, so the warm water follows from the cold one.
        warm = ct.liquid(cold) + joule
        h = ct.moist(air_k, w_in, self.p) + (warm - (1 - gone) * ct.liquid(cold)) / ratio
        t = ct.warmth(h, w, self.p, air_k + 12)
        thick, light = heavy(air_k, w_in, self.p), heavy(t, w, self.p)
        mean = (thick + light) / 2
        speed = ratio * self.load * (1 + w_in) / mean
        pull = self.height * G * (thick - light)
        return np.stack([(top - warm) / joule, gone - lost, (pull - self.resistance / 2 * mean * speed**2) / 50.0]), (t, w, pull, speed)

    def run(self, joule, air_k, humidity, steps=8, start=None):
        """joule: heat for each kilogram of water that comes. start: cooled water, lost share and air over water of a tower near this one."""
        steam = humidity * ct.saturated(air_k)[0]
        w_in = ct.RATIO * steam / (self.p - steam)
        bulb = ct.wet_bulb(air_k, w_in, self.p)
        n = len(air_k)
        plain = lambda approach: np.stack([bulb + approach, 0.8 * joule / 2.42e6, np.full(n, 0.65)])
        approach = np.full(n, 12.0 if start is None else 36.0)
        x = plain(approach) if start is None else np.array(start)
        d = np.array([1e-3, 1e-7, 1e-4])
        four = lambda a: np.tile(a, 4) if np.ndim(a) else a
        big = Tower(four(self.height), four(self.resistance), four(self.load), [four(a) for a in self.law], self.p)
        best, least, step, share = x, np.full(n, np.inf), np.zeros_like(x), np.ones(n)
        for turn in range(200):
            stack = np.concatenate([x] + [x + d[:, None] * (np.arange(3) == j)[:, None] for j in range(3)], axis=1)
            f, _ = big.miss(stack, four(joule), four(air_k), four(w_in), steps)
            f = f.reshape(3, 4, n)
            sound = np.isfinite(f).all(axis=(0, 1))
            f = np.where(sound, f, 0.0)
            here = f[:, 0]
            far = np.where(sound, np.abs(here).max(axis=0), np.inf)
            # Only a step that makes the misses smaller is taken. Another one is halved, and so is one into air that no law can describe.
            nearer = (far < least) | (far < 1e-8)
            best, least = np.where(nearer, x, best), np.where(nearer, far, least)
            if least.max() < 1e-8:  # the search for the air's temperature inside ends at about 1e-9
                break
            slope = np.stack([(f[:, j + 1] - here) / d[j] for j in range(3)], axis=1)  # equation, unknown, case
            slope[:, :, ~nearer] = np.eye(3)[:, :, None]
            newton = np.linalg.solve(slope.transpose(2, 0, 1), here.T[:, :, None])[:, :, 0].T
            cut = np.minimum(1.0, np.array([4.0, 0.01, 0.2])[:, None] / np.maximum(np.abs(newton), 1e-300)).min(axis=0)
            step, share = np.where(nearer, cut * newton, step), np.where(nearer, 1.0, share / 2)
            x = best - share * step
            x = np.stack([np.maximum(x[0], bulb + 1e-3), np.clip(x[1], 0, 0.1), np.clip(x[2], 0.05, 5)])
            # Water that starts too far above the wet bulb makes hot damp air run away on its climb. A state that is stuck begins again three times nearer to it.
            stuck = (share < 1e-3) & (least >= 1e-8)
            approach = np.where(stuck, approach / 3, approach)
            x, best = (np.where(stuck, plain(approach), now) for now in (x, best))
            least, step, share = np.where(stuck, np.inf, least), np.where(stuck, 0.0, step), np.where(stuck, 1.0, share)
        else:
            raise ValueError(f"not settled: {(least >= 1e-8).sum()} cases, {least.max():.1e}")
        _, (t, w, pull, speed) = self.miss(best, joule, air_k, w_in, steps)
        return {"cold": best[0], "lost": best[1], "ratio": best[2], "bulb": bulb, "top": t, "pull": pull, "speed": speed, "turns": turn, "state": best}


if __name__ == "__main__":
    start = time.time()
    weather = ((0.0, 0.8), (10.0, 0.75), (20.0, 0.65), (30.0, 0.5))
    cases = [(a + 273.15, h, r) for a, h in weather for r in (4.0, 7.0, 10.0)]
    air_k, humid, reach = (np.array(c) for c in zip(*cases))
    tower = Tower(110.0, 60.0, 2.2, (1.5, 0.7), 100_000.0)
    # The old table fixes the range in kelvin, this one the heat; the water's heat capacity turns one into the other within the last digits.
    joule = ct.liquid(300.0 + reach) - ct.liquid(np.full_like(reach, 300.0))
    for _ in range(3):
        out = tower.run(joule, air_k, humid)
        joule = ct.liquid(out["cold"] + reach) - ct.liquid(out["cold"])
    out = tower.run(joule, air_k, humid)
    old = re.findall(r"air/water ([\d.]+), cold water +([\d.]+) C.*?lost +([\d.]+)", Path(sys.argv[2]).read_text()) if len(sys.argv) > 2 else []
    for i, (a, h, r) in enumerate(cases):
        heat = joule[i] + out["lost"][i] * ct.liquid(out["cold"][i : i + 1])[0]
        line = f"{a - 273.15:3.0f} C {h:.0%} {r:4.1f} K: air/water {out['ratio'][i]:.4f}, cold {out['cold'][i] - 273.15:6.3f} C, lost {out['lost'][i] / heat * 1e9:6.2f} kg/GJ, pull {out['pull'][i]:5.1f} Pa, {out['speed'][i]:.2f} m/s"
        print(line + (f"   old {', '.join(old[i])}" if old else ""))
    print(f"{out['turns']} turns; {time.time() - start:.1f} s; ENDED")
