/**
 * The year under the headline: 8,760 hours of real weather, each one a square, and the plant standing in whichever is
 * picked. The map and its two sliders do the same thing, so nothing here needs a pointer.
 */
import { before, cell, COLUMNS, hourAt, HOURS, indexAt, says, wall, warmth, weather, when, type Year } from "../hours";
import { reads } from "../readings";
import { balance, type Moment } from "./motion";

declare const WEATHER: string;

/** Cold, mild and hot, as the map and its key show them. */
const RAMP: [number, number, number][] = [[92, 150, 255], [58, 78, 128], [52, 46, 66], [150, 84, 62], [255, 160, 96]];
function shade(t: number): [number, number, number] {
  const at = Math.max(0, Math.min(0.9999, t)) * (RAMP.length - 1);
  const [a, b] = [RAMP[Math.floor(at)]!, RAMP[Math.floor(at) + 1]!];
  return a.map((v, i) => Math.round(v + (b[i]! - v) * (at % 1))) as [number, number, number];
}

/** `show` puts the plant into an hour, and is done when its sky is up. */
export function year(bar: HTMLElement, show: (of: Moment) => Promise<void>): { read(): void } {
  const find = <T extends HTMLElement>(q: string) => bar.querySelector<T>(q)!;
  const [name, degrees, sky, line] = [find("[data-when]"), find("[data-warmth]"), find("[data-sky]"), find("[data-air]")];
  const [open, box, map, canvas] = [find<HTMLButtonElement>("[data-year]"), find(".year"), find(".year-map"), find<HTMLCanvasElement>("canvas")];
  const [mark, hover] = [find(".year-here"), find(".year-tip")];
  const [day, hour] = [find<HTMLInputElement>("[data-day]"), find<HTMLInputElement>("[data-clock]")];
  let record: Promise<Year> | undefined;
  const load = () => (record ??= fetch(WEATHER).then((r) => {
    if (!r.ok) throw Error(`The weather did not load: ${r.status}`);
    return r.json() as Promise<Year>;
  }).catch((e) => {
    record = undefined;
    throw e;
  }));
  let at = Number(bar.dataset.at);

  /* ---------- What is on show ---------- */
  let asked = 0;
  async function read() {
    const mine = ++asked;
    const facts = await balance();
    if (mine === asked && facts) line.innerHTML = reads(facts);
  }
  /** Only one hour is worked on at a time, and after it the last one that was asked for. */
  let next: number | undefined;
  let busy = false;
  async function pick(i: number) {
    next = i;
    if (busy) return;
    busy = true;
    bar.setAttribute("aria-busy", "true");
    try {
      const y = await load();
      while (next !== undefined) {
        at = next;
        next = undefined;
        const h = hourAt(y, at);
        [name.textContent, degrees.textContent, sky.textContent] = [when(h), warmth(h), weather(h)];
        settle(y);
        await show({ hour: h, before: before(y, at) });
        await read();
      }
    } catch (error) {
      console.info("That hour is not to be had:", error);
    } finally {
      busy = false;
      bar.removeAttribute("aria-busy");
    }
  }
  /** Puts the mark, the sliders and the buttons where the hour is. */
  function settle(y: Year) {
    for (const b of bar.querySelectorAll<HTMLElement>("[data-hour]")) b.setAttribute("aria-pressed", String(Number(b.dataset.hour) === at));
    const [x, r] = cell(at);
    mark.style.left = `${((x + 0.5) / COLUMNS) * 100}%`;
    mark.style.top = `${((r + 0.5) / 24) * 100}%`;
    [day.value, hour.value] = [String(x), String(r)];
    for (const s of [day, hour]) s.style.setProperty("--at", `${(Number(s.value) / Number(s.max)) * 100}%`);
    label(y);
  }
  function label(y: Year) {
    const h = hourAt(y, indexAt(Number(day.value), Number(hour.value)));
    for (const s of [day, hour]) s.setAttribute("aria-valuetext", when(h));
    [find("[data-day-reads]").textContent, find("[data-clock-reads]").textContent] = [wall(h).date, wall(h).time];
  }

  /* ---------- The map ---------- */
  function paint(y: Year) {
    const [w, h] = [canvas.clientWidth, canvas.clientHeight];
    if (!w || !h) return;
    const dense = Math.min(2, devicePixelRatio);
    [canvas.width, canvas.height] = [Math.round(w * dense), Math.round(h * dense)];
    const g = canvas.getContext("2d")!;
    const [cw, ch] = [canvas.width / COLUMNS, canvas.height / 24];
    const [low, high] = [Number(bar.dataset.low), Number(bar.dataset.high)];
    for (let i = 0; i < HOURS; i++) {
      const [x, r] = cell(i);
      g.fillStyle = `rgb(${shade((hourAt(y, i).celsius - low) / (high - low))})`;
      // Neighbours overlap by a hair, so that no seam shows between them.
      g.fillRect(x * cw, r * ch, cw + 0.6, ch + 0.6);
    }
    // Sunrise and sunset, where the sun's middle is .83 degrees down and its upper edge touches the horizon.
    const sun = y.year.sun!;
    g.strokeStyle = "rgb(255 236 190 / .8)";
    g.lineWidth = 1.2 * dense;
    for (const up of [true, false]) {
      g.beginPath();
      let begun = false;
      for (let i = 1; i < HOURS; i++) {
        const [a, b] = [sun[i - 1]! + 0.83, sun[i]! + 0.83];
        if (up ? !(a < 0 && b >= 0) : !(a >= 0 && b < 0)) continue;
        const [x, r] = cell(i);
        g[begun ? "lineTo" : "moveTo"]((x + 0.5) * cw, (r - 0.5 + a / (a - b)) * ch);
        begun = true;
      }
      g.stroke();
    }
  }
  const spot = (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect();
    return indexAt(Math.floor(((e.clientX - r.left) / r.width) * COLUMNS), Math.floor(((e.clientY - r.top) / r.height) * 24));
  };
  const point = async (e: PointerEvent) => {
    const y = await load();
    const h = hourAt(y, spot(e));
    const r = map.getBoundingClientRect();
    hover.hidden = false;
    hover.innerHTML = `<b>${when(h)}</b>${says(h)}`;
    hover.style.left = `${Math.max(116, Math.min(r.width - 116, e.clientX - r.left))}px`;
  };
  map.addEventListener("pointermove", (e) => void point(e).catch(() => {}));
  map.addEventListener("pointerleave", () => (hover.hidden = true));
  map.addEventListener("click", (e) => void pick(spot(e as PointerEvent)));

  /* ---------- Controls ---------- */
  open.addEventListener("click", async () => {
    const shut = box.hidden;
    box.hidden = !shut;
    open.setAttribute("aria-expanded", String(shut));
    if (!shut) return;
    try {
      const y = await load();
      settle(y);
      paint(y);
      // The map opens under the plant, often past the foot of the window.
      box.scrollIntoView({ block: "nearest" });
    } catch (error) {
      console.info("The year is not to be had:", error);
      box.hidden = true;
      open.setAttribute("aria-expanded", "false");
    }
  });
  bar.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLElement>("[data-hour]");
    if (b) void pick(Number(b.dataset.hour));
  });
  for (const s of [day, hour]) {
    s.addEventListener("input", (e) => {
      // The sliders of the console beside these belong to the engine, and these do not.
      e.stopPropagation();
      s.style.setProperty("--at", `${(Number(s.value) / Number(s.max)) * 100}%`);
      void load().then(label, () => {});
    });
    s.addEventListener("change", () => void pick(indexAt(Number(day.value), Number(hour.value))));
  }
  new ResizeObserver(() => {
    if (!box.hidden) void load().then(paint, () => {});
  }).observe(map);
  bar.classList.add("on");
  return { read: () => void read().catch(() => {}) };
}
