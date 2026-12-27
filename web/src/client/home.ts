/** The page's behaviour: the chapter marker, share links, and figures that come alive as they come near. */
import { figures } from "virtual:figures";
import type { Figure, State } from "../figure";
import { readings } from "../format";
import { ahead, call, stopwatch } from "./engine";

const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Makes `into` look like `from` without replacing nodes that match, so bars and pins glide to new values. */
function morph(into: Element, from: Element) {
  const a = [...into.childNodes];
  const b = [...from.childNodes];
  b.forEach((next, i) => {
    const now = a[i];
    if (!now) into.append(next);
    else if (now.nodeType !== next.nodeType || now.nodeName !== next.nodeName) now.replaceWith(next);
    else if (now instanceof Element && next instanceof Element) {
      for (const { name } of [...now.attributes]) if (!next.hasAttribute(name)) now.removeAttribute(name);
      for (const { name, value } of [...next.attributes]) if (now.getAttribute(name) !== value) now.setAttribute(name, value);
      morph(now, next);
    } else if (now.nodeValue !== next.nodeValue) now.nodeValue = next.nodeValue;
  });
  for (const extra of a.slice(b.length)) extra.remove();
}
function redraw(into: Element, markup: string) {
  const next = document.createElement("div");
  next.innerHTML = markup;
  morph(into, next);
}

function readControls(el: HTMLElement, state: State) {
  for (const input of el.querySelectorAll<HTMLInputElement>("[data-k]")) {
    if (input.type === "radio" && !input.checked) continue;
    if ("num" in input.dataset) {
      const n = Number(input.value);
      if (input.value === "" || !Number.isFinite(n)) continue;
      state[input.dataset.k!] = input.type === "number" ? Math.round(Math.min(Number(input.max), Math.max(Number(input.min), n))) : n;
    } else state[input.dataset.k!] = input.value;
  }
}
function writeControls(el: HTMLElement, state: State, typing?: EventTarget | null) {
  for (const input of el.querySelectorAll<HTMLInputElement>("[data-k]")) {
    const value = String(state[input.dataset.k!]);
    if (input.type === "radio") input.checked = input.value === value;
    else if (input !== typing) input.value = value;
    if (input.type === "range") input.style.setProperty("--at", `${((Number(value) - Number(input.min)) / (Number(input.max) - Number(input.min))) * 100}%`);
  }
  for (const out of el.querySelectorAll<HTMLOutputElement>("[data-reads]")) out.textContent = readings[out.dataset.as!]!(Number(state[out.dataset.reads!]));
  for (const chip of el.querySelectorAll<HTMLElement>(".fig-ctl [data-set]")) {
    const set = JSON.parse(chip.dataset.set!) as State;
    chip.setAttribute("aria-pressed", String(Object.entries(set).every(([k, v]) => state[k] === v)));
  }
}

type Axis = [k: string, min: number, max: number, step: number];
const along = ([, min, max, step]: Axis, part: number) => {
  const v = min + Math.max(0, Math.min(1, part)) * (max - min);
  return Math.max(min, Math.min(max, min + Math.round((v - min) / step) * step));
};

export interface Live {
  el: HTMLElement;
  onData?: (state: State, data: any) => void;
}
/** Joins a figure's controls to its engine and its drawing. Only the newest answer is ever drawn. */
export function bind({ el, onData }: Live, fig: Figure) {
  const state: State = { ...fig.start };
  const out = el.querySelector<HTMLElement>(".fig-out")!;
  const says = el.querySelector<HTMLElement>(".fig-say");
  const tag = el.querySelector<HTMLElement>("[data-took]");
  /** A drawing wider than the screen keeps its chosen part in view. */
  let shown = "";
  const follow = () => {
    const box = out.querySelector<HTMLElement>(".scroller");
    const on = box?.querySelector<Element>("[aria-pressed=true]");
    if (!box || !on || box.scrollWidth <= box.clientWidth || on.getAttribute("aria-label") === shown) return;
    const [a, b] = [on.getBoundingClientRect(), box.getBoundingClientRect()];
    box.scrollTo({ left: box.scrollLeft + a.left + a.width / 2 - b.left - b.width / 2, behavior: shown && !calm ? "smooth" : "instant" });
    shown = on.getAttribute("aria-label")!;
  };
  let busy = false;
  let again = false;
  async function refresh() {
    if (busy) {
      again = true;
      return;
    }
    busy = true;
    const slow = setTimeout(() => el.classList.add("working"), 160);
    const now = { ...state };
    const took = stopwatch();
    try {
      const data = await fig.load(
        now,
        call,
        (text) => {
          const note = out.querySelector("[data-note]");
          if (note) note.textContent = text;
        },
        () => void refresh(),
      );
      if (data?.ok === false) throw Error(data.error);
      redraw(out, fig.view(now, data));
      if (says && fig.say) redraw(says, fig.say(now, data));
      const spent = took();
      if (tag && spent !== undefined) tag.textContent = `Solved here in ${spent < 1 ? "under 1" : Math.round(spent)} ms`;
      follow();
      el.classList.remove("broken");
      onData?.(now, data);
    } catch (error) {
      console.error(`${el.dataset.fig}:`, error);
      el.classList.add("broken");
    } finally {
      clearTimeout(slow);
      el.classList.remove("working");
      busy = false;
      if (again) {
        again = false;
        void refresh();
      }
    }
  }
  function press(target: HTMLElement) {
    if (target.dataset.set) {
      const set = JSON.parse(target.dataset.set) as State;
      if (Object.entries(set).every(([k, v]) => state[k] === v)) return;
      Object.assign(state, set);
    } else {
      const [k, by] = target.dataset.add!.split(":") as [string, string];
      state[k] = Math.max(0, Number(state[k]) + Number(by));
    }
    writeControls(el, state);
    void refresh();
  }
  readControls(el, state);
  writeControls(el, state);
  el.addEventListener("input", (event) => {
    readControls(el, state);
    writeControls(el, state, event.target);
    void refresh();
  });
  el.addEventListener("change", () => writeControls(el, state));
  el.addEventListener("click", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-set],[data-add]");
    if (!target) return;
    press(target);
    // On a phone the answer to a row can sit below the screen, so go to it.
    const detail = target.closest(".board") && el.querySelector(".board-split .side");
    if (detail && detail.getBoundingClientRect().top > innerHeight * 0.8) detail.scrollIntoView({ block: "center", behavior: calm ? "instant" : "smooth" });
  });
  // A drawn button answers the keys a real one does.
  el.addEventListener("keydown", (event) => {
    const target = (event.target as Element).closest<HTMLElement>("[role=button][data-set]");
    if (!target || (event.key !== "Enter" && event.key !== " ")) return;
    event.preventDefault();
    press(target);
  });
  // With a mouse, pointing is enough to read a tile.
  el.addEventListener("pointerover", (event) => {
    if (event.pointerType !== "mouse") return;
    const target = (event.target as Element).closest<HTMLElement>("[data-peek]");
    if (target) press(target);
  });
  el.addEventListener("pointerdown", (event) => {
    const pad = (event.target as Element).closest<HTMLElement>("[data-pad]");
    if (!pad || event.button) return;
    const { x, y } = JSON.parse(pad.dataset.pad!) as { x: Axis; y: Axis };
    const move = (e: PointerEvent) => {
      const box = pad.getBoundingClientRect();
      const [a, b] = [along(x, (e.clientX - box.left) / box.width), along(y, 1 - (e.clientY - box.top) / box.height)];
      if (state[x[0]] === a && state[y[0]] === b) return;
      state[x[0]] = a;
      state[y[0]] = b;
      writeControls(el, state);
      void refresh();
    };
    const done = () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", done);
      removeEventListener("pointercancel", done);
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", done);
    addEventListener("pointercancel", done);
    move(event);
  });
  void refresh();
}

async function mount(el: HTMLElement) {
  try {
    const module = await figures[el.dataset.fig!]!();
    if (typeof module.default === "function") module.default(el);
    else if (el.dataset.fig === "plant") {
      // The console answers at once; the 3D plant joins when the browser has a moment.
      let last: [State, any] | undefined;
      let draw: ((state: State, data: any) => void) | undefined;
      bind({ el, onData: (state, data) => ((last = [state, data]), draw?.(state, data)) }, module.default);
      const idle = window.requestIdleCallback ?? ((f: () => void) => setTimeout(f, 200));
      idle(async () => {
        const [{ stage }, { year }] = await Promise.all([import("./stage"), import("./year")]);
        const { set, hour } = stage(calm);
        const bar = el.querySelector<HTMLElement>(".hour");
        const live = bar && hour ? year(bar, hour) : undefined;
        // Without 3D there is no plant to put into another hour.
        if (!live) bar?.classList.add("off");
        draw = (state, data) => {
          set(state, data);
          live?.read();
        };
        if (last) draw(...last);
      });
    } else bind({ el }, module.default);
    if (el.dataset.fig === "month") void import("../figures/month").then(({ soon }) => ahead(soon()));
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    el.classList.add("broken");
  }
}

const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      near.unobserve(e.target);
      void mount(e.target as HTMLElement);
    }
  },
  { rootMargin: "700px 0px" },
);
/**
 * The cutaway machines. A computer sets up their canvas while the plant's photograph still stands, when nothing moves that
 * could stop, and builds them as soon as the plant is up, so that they are there when the visitor comes. A phone has less
 * room, and waits with all of it until they are near.
 */
const shopfloor = document.querySelector<HTMLElement>("#machines");
if (shopfloor) {
  const near = (margin: number) =>
    new Promise<void>((done) => {
      const coming = new IntersectionObserver(([e]) => {
        if (!e!.isIntersecting) return;
        coming.disconnect();
        done();
      }, { rootMargin: `${margin}px 0px` });
      coming.observe(shopfloor);
    });
  const tabs = [...shopfloor.querySelectorAll<HTMLElement>("[role=tab]")];
  /** Opens a machine's tab and its text. This works before the machines are there; they start with the one whose tab is open. */
  const open = (id: string) => {
    for (const t of tabs) {
      const on = t.dataset.machine === id;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
      document.getElementById(`bench-${t.dataset.machine}`)!.hidden = !on;
    }
  };
  shopfloor.addEventListener("click", (e) => {
    const tab = (e.target as Element).closest<HTMLElement>("[role=tab]");
    if (tab) open(tab.dataset.machine!);
  });
  // A figure further down can name an exhibit. Without this its link still leads to the section.
  document.addEventListener("click", (e) => {
    const link = (e.target as Element).closest<HTMLElement>("[data-exhibit]");
    const tab = link && tabs.find((t) => t.dataset.machine === link.dataset.exhibit);
    if (!tab) return;
    e.preventDefault();
    tab.click();
    tab.scrollIntoView({ block: "nearest", inline: "center", behavior: "instant" });
    tab.focus({ preventScroll: true });
    shopfloor.querySelector(".bench-box")!.scrollIntoView({ block: "start" });
  });
  tabs[0]!.parentElement!.addEventListener("keydown", (e) => {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by) return;
    e.preventDefault();
    const next = tabs[(tabs.findIndex((t) => t.ariaSelected === "true") + by + tabs.length) % tabs.length]!;
    next.focus();
    next.click();
  });
  const wide = matchMedia("(min-width: 900px)").matches;
  const up = new Promise<void>((done) => addEventListener("plant-up", () => setTimeout(done, 1200), { once: true }));
  const wanted = Promise.race([near(250), up.then(() => (wide ? undefined : near(1200)))]);
  (wide ? Promise.resolve() : wanted)
    .then(() => import("./bench"))
    .then(({ bench }) => bench(shopfloor, calm, wanted, open))
    .catch((error) => {
      shopfloor.classList.add("still");
      // The photograph shows the first machine, so the text beside it does too.
      open(tabs[0]!.dataset.machine!);
      console.info("The cutaway machines are off:", error);
    });
}
/** Moving dashes only run while someone could see them. */
const inView = new IntersectionObserver((entries) => {
  for (const e of entries) e.target.classList.toggle("inview", e.isIntersecting);
});
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) {
  near.observe(el);
  inView.observe(el);
}

/* ---------- Header ---------- */
const chapters = [...document.querySelectorAll<HTMLElement>("[data-chapter]")];
const spies = [...document.querySelectorAll<HTMLElement>("[data-spy]")];
const bar = document.querySelector<HTMLElement>(".progress i");
let current = "-";
let queued = 0;
function scrolled() {
  queued = 0;
  document.body.classList.toggle("scrolled", scrollY > 24);
  const room = document.documentElement.scrollHeight - innerHeight;
  if (bar) bar.style.transform = `scaleX(${room > 0 ? Math.min(1, scrollY / room) : 0})`;
  const mid = innerHeight * 0.42;
  const id = chapters.findLast((c) => c.getBoundingClientRect().top <= mid)?.dataset.chapter ?? "";
  if (id === current) return;
  current = id;
  for (const a of spies) {
    if (a.dataset.spy === id) a.setAttribute("aria-current", "true");
    else a.removeAttribute("aria-current");
  }
}
addEventListener("scroll", () => (queued ||= requestAnimationFrame(scrolled)), { passive: true });

// A chapter's own address opens the page at that chapter.
const asked = location.pathname.replaceAll("/", "");
const opened = location.hash || !asked ? null : document.getElementById(asked);
if (opened?.dataset.chapter) {
  history.scrollRestoration = "manual";
  opened.scrollIntoView({ behavior: "instant" });
  // Fonts that arrive late can rewrap the chapters above, so line it up once more unless the reader has moved.
  const moved = new AbortController();
  for (const kind of ["wheel", "touchstart", "pointerdown", "keydown"]) addEventListener(kind, () => moved.abort(), { passive: true, signal: moved.signal });
  document.fonts.ready.then(() => {
    if (!moved.signal.aborted) opened.scrollIntoView({ behavior: "instant" });
    moved.abort();
  });
}
scrolled();

document.addEventListener("click", async (event) => {
  const link = (event.target as Element).closest<HTMLAnchorElement>("[data-share]");
  if (!link || event.metaKey || event.ctrlKey || event.shiftKey) return;
  event.preventDefault();
  const label = link.querySelector("span")!;
  const title = link.closest("section")!.querySelector("h2")!.textContent!.replace(/\s+/g, " ").trim();
  try {
    if (navigator.share && matchMedia("(pointer: coarse)").matches) await navigator.share({ title, url: link.href });
    else {
      await navigator.clipboard.writeText(link.href);
      label.textContent = "Link copied";
      setTimeout(() => (label.textContent = "Share"), 1800);
    }
  } catch (error) {
    // Closing the share sheet is a choice. Anything else leaves the address where it can be copied by hand.
    if ((error as Error).name !== "AbortError") location.href = link.href;
  }
});

const menu = document.querySelector<HTMLDetailsElement>(".menu");
if (menu) {
  addEventListener("click", (event) => {
    const target = event.target as HTMLElement;
    if (menu.open && (!menu.contains(target) || target.closest("a"))) menu.open = false;
  });
  addEventListener("keydown", (event: KeyboardEvent) => {
    if (event.key !== "Escape" || !menu.open) return;
    menu.open = false;
    menu.querySelector("summary")!.focus();
  });
}
