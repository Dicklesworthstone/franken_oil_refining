/**
 * The gas plant at work, in the colors of the temperatures that FORL gives its stages. `data/gas.json` says what every stage
 * holds and passes on, and `plant3d/gasplant.ts` where it stands. The slider goes through all stages of all four towers, the
 * two kettles and the drum under the condensers among them.
 */
import { Group, Mesh } from "three";
import { ABSORBER, DESORBER, DRAWN, DRUM, FEED, GAS, KETTLES, PANS, REABSORBER, STABILIZER, STOPS, stopOf, TOWERS, type Standing } from "../plant3d/gasplant";
import { falls, inward, panels, valves, type Panel } from "../plant3d/trayed";
import type { Build } from "./builds";
import { BACKED, froth, hues, lain, lining, Oil, pool, TOP, tray, valved, warmth, wisps } from "./froth";
import { metal } from "./metal";
import { geometry } from "./works";

const kelvins = [GAS.drum.kelvin, ...STOPS.map((s) => s.kelvin)];
export const [COLD, HOT] = [Math.min(...kelvins), Math.max(...kelvins)];
export const hue = hues(COLD, HOT);
export const chosen = (at: number) => 1 + Math.round(at * (STOPS.length - 1));
const NAMES = { absorber: "Absorber", reabsorber: "Reabsorber", desorber: "Desorber", stabilizer: "Stabilizer" };

/** At these pressures vapor takes little room, so more wisps are drawn for a cubic meter of it than in the crude tower. */
const CROWD = 5;

/** Trays that a pipe from outside also feeds, counted from the top. */
const FEEDS: [Standing, number][] = [[REABSORBER, 1], [ABSORBER, 1], [ABSORBER, 2], [DESORBER, 1], [STABILIZER, 1], [STABILIZER, FEED], ...PANS.map((n): [Standing, number] => [ABSORBER, n + 1])];

export const gasworks: Build = (drawn, _, small) => {
  const group = new Group();
  const paint = metal();
  const steel = new Mesh(geometry(drawn.still), paint);
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const [time, probe] = [{ value: 0 }, { value: 0 }];
  const last = (s: Standing) => s.tower.trays.at(-1)!;

  const oil = new Oil();
  for (const s of TOWERS) {
    s.tower.trays.forEach((t, i) => {
      const n = i + 1;
      const next = s.pans.includes(n) ? s.decks[i]! - DRAWN : (s.decks[i + 1] ?? s.sump);
      tray(oil, hue(t.kelvin), s.wet[i]!, s.decks[i]!, next, panels(s, n), falls(s, n), s.r, s.x, stopOf(s, s.tower.first + i));
    });
    pool(oil, s.x, s.r - 0.01, s.sump, s.foot, hue(last(s).kelvin));
  }
  // What comes in from outside lands where the oil of the tray above does.
  for (const [s, n] of FEEDS) {
    const [t, w, y] = [s.tower.trays[n - 1]!, s.wet[n - 1]!, s.decks[n - 1]!];
    const id = stopOf(s, s.tower.first + n - 1);
    const level = y + w.clear * 2;
    for (const [a, b] of s.middle || inward(n) ? falls(s, n + 1) : falls(s, n - 1)) {
      // No downcomer ends over the top tray, nor over one below a pan, so their landing places are filled here.
      if (n === 1 || s.pans.includes(n - 1)) {
        oil.face(s.x + a, s.x + b, y, level, 0.02, w.clear * 2, hue(t.kelvin), BACKED, id);
        oil.top(a, b, level, s.r, s.x, 0.05, w.froth, hue(t.kelvin), TOP, id);
      }
      for (const z of [-0.18, -0.3, -0.42]) for (const run of [-1, 1]) oil.fall(s.x + (a + b) / 2, y + 0.3, level, 0.12, 0.04, hue(t.kelvin), id, run, z);
    }
  }
  lain(oil, DRUM, hue(GAS.drum.kelvin), 0);
  for (const q of KETTLES) lain(oil, q, hue(q.ends.kelvin), stopOf(q.of, q.ends.stage), true);
  const wet = new Mesh(oil.drawn(), froth(probe, time));
  wet.receiveShadow = true;
  group.add(wet);

  const warm = warmth();
  for (const s of TOWERS) {
    const trays = s.tower.trays;
    group.add(new Mesh(lining(hue, s.r - 0.012, s.x, [[s.top - 0.02, trays[0]!.kelvin], ...trays.map((t, i): [number, number] => [s.decks[i]!, t.kelvin]), [s.foot + 0.05, trays.at(-1)!.kelvin]]), warm));
  }

  const deckful = valved(geometry(drawn.parts.valve!), paint);
  const { rising, puff, roll, drawn: curls } = wisps(small, time);
  const middle: Panel[] = [{ from: -0.2, to: 0.2 }];
  for (const s of TOWERS) {
    s.tower.trays.forEach((t, i) => {
      const n = i + 1;
      const far = deckful(panels(s, n).flatMap((p) => valves(p.from, p.to, small ? 0.35 : Math.min(0.9, s.r), s.r)), 0, 0);
      far.position.set(s.x, s.decks[i]! + s.wet[i]!.lift, 0);
      group.add(far);
      const high = i ? s.decks[i - 1]! - (s.pans.includes(i) ? DRAWN : 0) - 0.01 : s.top + 0.3;
      rising((t.vapor / t.thin) * CROWD, s.wet[i]!.vapor, s.decks[i]! + 0.012, high, panels(s, n), i ? panels(s, i) : middle, hue(t.kelvin), s.r, s.x);
    });
    // From the gas's way in under the lowest tray.
    const [t, y] = [last(s), s.decks.at(-1)!];
    rising((t.vapor / t.thin) * CROWD, s.wet.at(-1)!.vapor, s.sump + 0.05, y - 0.01, panels(s, s.decks.length), panels(s, s.decks.length), hue(t.kelvin), s.r, s.x);
  }
  // Over the boiling oil of a kettle, vapor gathers toward its way out.
  for (const q of KETTLES) {
    const wide = 0.86 * Math.sqrt(q.r ** 2 - (q.level - q.y) ** 2);
    for (let j = 0; j < (small ? 60 : 160); j++) {
      const [x, z] = [(2 * roll() - 1) * wide, -0.04 - 1.4 * roll()];
      puff([q.x + x, q.level + 0.01, z], [q.x + x * 0.4, q.y + 0.9 * q.r, z - 0.2], hue(q.ends.kelvin), (q.y + 0.9 * q.r - q.level) / 0.7, roll() * 60);
    }
  }
  group.add(curls());

  let n = 1;
  const hourly = (kgs: number) => Math.round(kgs * 3.6);
  return {
    group,
    load(at) {
      n = chosen(at);
      probe.value = n;
    },
    level: () => STOPS[n - 1]!.y,
    across: () => STOPS[n - 1]!.x,
    pose: (_m, dt) => void (time.value += dt),
    read() {
      const s = STOPS[n - 1]!;
      return [NAMES[s.of.name], s.stage, Math.round(s.kelvin - 273.15), hourly(s.vapor), hourly(s.liquid)];
    },
  };
};
