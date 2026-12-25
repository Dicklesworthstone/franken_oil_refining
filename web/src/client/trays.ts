/**
 * The crude tower at work, in the colors of the temperatures that FORL gives its trays. `data/crude.json` says what every
 * tray holds and passes on, and `plant3d/column.ts` what that makes of it: how deep the froth stands, how full the
 * downcomers are, how fast oil and vapor go. All of it moves here at that speed. The slider picks a tray.
 */
import { Group, Mesh } from "three";
import { deck, falls, HORN, panels, R, SIDE_R, SIDE_X, sidePanel, SIDES, sideways, STEP, SUMP, TRAYS, valves, WET } from "../plant3d/column";
import tower from "../../data/crude.json";
import type { Build } from "./builds";
import { BACKED, froth, hues, lining, Oil, pool, TOP, TRAIL, tray, valved, warmth, wisps } from "./froth";
import { metal } from "./metal";
import { geometry } from "./works";

const kelvins = TRAYS.map((t) => t.kelvin);
const [COLD, HOT] = [Math.min(...kelvins), Math.max(...kelvins)];
export const hue = hues(COLD, HOT);
/** The tray that the slider points at, counted from the top. */
export const chosen = (at: number) => 1 + Math.round(at * (TRAYS.length - 1));

export const crude: Build = (drawn, _, small) => {
  const group = new Group();
  const paint = metal();
  const steel = new Mesh(geometry(drawn.still), paint);
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const [time, probe] = [{ value: 0 }, { value: 0 }];

  // Oil: on every deck, in every downcomer, and in the feet of the towers.
  const oil = new Oil();
  TRAYS.forEach((t, i) => {
    const n = i + 1;
    tray(oil, hue(t.kelvin), WET[i]!, deck(n), n < TRAYS.length ? deck(n + 1) : SUMP, panels(n), falls(n), R, 0, n);
  });
  // The oil that comes back from outside lands beside the top tray's two passes.
  const [first, cold] = [WET[0]!, hue(TRAYS[0]!.kelvin)];
  for (const [a, b] of falls(2)) {
    const level = deck(1) + first.clear * 2;
    oil.face(a, b, deck(1), level, 0.02, first.clear * 2, cold, BACKED, 1);
    oil.top(a, b, level, R, 0, 0.05, first.froth, cold, TOP, 1);
    for (const z of [-0.26, -0.36, -0.47, -0.6]) for (const run of [-1, 1]) oil.fall((a + b) / 2, deck(1) + 0.36, level, 0.12, 0.05, cold, 1, run, z);
  }
  const heavy = hue(TRAYS.at(-1)!.kelvin);
  pool(oil, 0, R - 0.01, SUMP, 6.0, heavy);
  for (const s of SIDES) {
    s.trays.forEach((t, i) => {
      const way = sideways(i);
      const edge = sidePanel(i).to;
      tray(oil, hue(t.kelvin), s.wet[i]!, s.decks[i]!, i < s.decks.length - 1 ? s.decks[i + 1]! : s.level, [sidePanel(i)], [way > 0 ? [edge, SIDE_R] : [-SIDE_R, edge]], SIDE_R, SIDE_X, -1);
    });
    pool(oil, SIDE_X, SIDE_R - 0.005, s.level, s.foot, hue(s.trays.at(-1)!.kelvin));
  }
  const wet = new Mesh(oil.drawn(), froth(probe, time));
  wet.receiveShadow = true;
  group.add(wet);

  const warm = warmth();
  const top = deck(1) + 1.6;
  for (const g of [
    lining(hue, R - 0.012, 0, [[top, TRAYS[0]!.kelvin], ...TRAYS.map((t, i): [number, number] => [deck(i + 1), t.kelvin]), [SUMP - 2, TRAYS.at(-1)!.kelvin]]),
    ...SIDES.map((s) => lining(hue, SIDE_R - 0.008, SIDE_X, [[s.top - 0.05, s.trays[0]!.kelvin], ...s.trays.map((t, i): [number, number] => [s.decks[i]!, t.kelvin]), [s.foot + 0.05, s.trays.at(-1)!.kelvin]])),
  ]) {
    // Without shadows: the light grazes this wall, and its shadow would come out in stripes.
    group.add(new Mesh(g, warm));
  }

  const deep = small ? 0.4 : 1.1;
  const deckful = valved(geometry(drawn.parts.valve!), paint);
  TRAYS.forEach((_, i) => {
    const spots = panels(i + 1).flatMap((p) => valves(p.from, p.to, deep));
    const far = deckful(spots, 0, 0);
    far.position.y = deck(i + 1) + WET[i]!.lift;
    group.add(far);
  });
  for (const s of SIDES) s.decks.forEach((y, i) => {
    const far = deckful(valves(sidePanel(i).from, sidePanel(i).to, deep, SIDE_R), 0, 0);
    far.position.set(SIDE_X, y + s.wet[i]!.lift, 0);
    group.add(far);
  });

  const { roll, rising, puff, drawn: curls } = wisps(small, time);
  TRAYS.forEach((t, i) => {
    if (!i) return;
    const [n, w] = [i + 1, WET[i]!];
    const under = n === tower.feed.tray ? TRAYS[n]! : t;
    rising((under.vapor + under.steam) / under.thin, w.vapor, deck(n) + 0.012, deck(n - 1) - 0.01, panels(n), panels(n - 1), hue(t.kelvin), R, 0);
  });
  // The crude comes out from under the horn: what has boiled rises, and the rest rains on the tray below.
  const inlet = { ...tower.feed, tray: TRAYS[tower.feed.tray - 1]! };
  const [lip, over, under] = [deck(tower.feed.tray) + HORN.lip, deck(tower.feed.tray - 1) - 0.01, deck(tower.feed.tray) + WET[tower.feed.tray - 1]!.froth];
  const flash = (n: number, high: number, speed: number) => {
    const c = hue(inlet.kelvin);
    for (let j = 0; j < n; j++) {
      const a = HORN.from + 0.05 + (3 * Math.PI - 2 * HORN.from - 0.1) * roll();
      const [r, way] = [R - 0.08 - (HORN.deep - 0.16) * roll(), high > lip ? 0.35 + 0.65 * roll() : 0.88 + 0.1 * roll()];
      const [takes, start] = [Math.abs(high - lip) / speed, roll() * 60];
      puff([Math.cos(a) * r, lip, Math.sin(a) * r], [Math.cos(a) * r * way, high, Math.sin(a) * r * way], c, takes, start, high > lip ? TRAIL : TRAIL * 0.4);
    }
  };
  const boiled = (inlet.flow * inlet.vapor) / inlet.tray.thin;
  flash(Math.ceil(boiled * (over - lip) * (small ? 2.6 : 5.4)), over, WET[tower.feed.tray - 2]!.vapor);
  flash(small ? 120 : 260, under, Math.sqrt((lip - under) * 9.80665 / 2));
  // Steam rises to the lowest tray from its pipe over the residue.
  const { pascal, kelvin } = TRAYS.at(-1)!;
  const steam = (tower.steam * 8.314462 * kelvin) / (pascal * 0.018015);
  rising(steam, steam / (Math.PI * R * R), SUMP + 0.05, deck(TRAYS.length) - 0.01, panels(TRAYS.length), panels(TRAYS.length), hue(kelvin), R, 0);
  // Over the top tray it gathers toward the pipe in the head, and under the lowest there is only steam.
  rising((TRAYS[0]!.vapor + TRAYS[0]!.steam) / TRAYS[0]!.thin, WET[0]!.vapor, deck(1) + 0.012, top + 0.9, panels(1), [{ from: -0.5, to: 0.5 }], hue(TRAYS[0]!.kelvin), R, 0);
  for (const s of SIDES) s.trays.forEach((t, i) => {
    const high = i ? s.decks[i - 1]! - 0.01 : s.top + 0.2;
    rising(((t.vapor + t.steam) / t.thin) * 4, s.wet[i]!.vapor, s.decks[i]! + 0.012, high, [sidePanel(i)], [sidePanel(Math.max(0, i - 1))], hue(t.kelvin), SIDE_R, SIDE_X);
  });
  group.add(curls());

  let n = 1;
  const hourly = (kgs: number) => Math.round(kgs * 3.6);
  const celsius = (kelvin: number) => Math.round(kelvin - 273.15);
  return {
    group,
    load(at) {
      n = chosen(at);
      probe.value = n;
    },
    level: () => deck(n) + STEP * 0.36,
    pose: (_m, dt) => void (time.value += dt),
    read() {
      const t = TRAYS[n - 1]!;
      return [n, celsius(t.kelvin), t.measured ? celsius(t.measured) : "–", hourly(t.vapor + t.steam), hourly(t.liquid)];
    },
  };
};
