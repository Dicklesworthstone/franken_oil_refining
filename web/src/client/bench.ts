/**
 * The cutaway machines. One canvas shows one machine at a time: `plant3d/machines.ts` draws its parts in the worker,
 * and the physics crate says where each part is. Nothing here is keyframed. A visitor turns the machine by hand,
 * picks a view, and sets the load it has to carry.
 */
import { ACESFilmicToneMapping, CircleGeometry, DirectionalLight, Mesh, PCFSoftShadowMap, PerspectiveCamera, PMREMGenerator, Scene, ShadowMaterial, SRGBColorSpace, Vector2, Vector3 } from "three";
import { exhibits, type Exhibit, type Name } from "../exhibits";
import { BLOW, COMP } from "../plant3d/machines";
import { blower, compressor, cooler, FLAME_STEPS, furnace, sulfur, type Build, type Shown } from "./builds";
import { chip } from "./chip";
import { CLEAR, crevices, Crevices, studio } from "./metal";
import { facts, machine, override, POSE, SHOWS, turn, watch, type Moved } from "./motion";

const TAU = Math.PI * 2;
const BAR = 1e5;

/** How each machine is run: which physics, how fast against real time, and which supply its slider sets. */
const SLOW = { compressor: 1 / 8, blower: 1 / 60, cooler: 1 / 8 };
const RUNS: Record<Name, { build: Build; shows: number; slow: [number, number, number]; flame: number; sets: "hydrogen" | "steam" | "air" | "recovered"; floor: number; dim?: number }> = {
  compressor: { build: compressor, shows: SHOWS.compressor, slow: [SLOW.compressor, 0, 0], flame: 0, sets: "hydrogen", floor: COMP.floor - 0.2 },
  blower: { build: blower, shows: SHOWS.blower, slow: [0, SLOW.blower, 0], flame: 0, sets: "air", floor: BLOW.floor - 0.275 },
  flame: { build: furnace, shows: SHOWS.flame, slow: [0, 0, 0], flame: FLAME_STEPS, sets: "air", floor: -1.89, dim: 0.42 },
  cooler: { build: cooler, shows: SHOWS.cooler, slow: [0, 0, SLOW.cooler], flame: 0, sets: "steam", floor: -2.35 },
  sulfur: { build: sulfur, shows: SHOWS.sulfur, slow: [0, 0, 0], flame: 0, sets: "recovered", floor: 0 },
};

/** Wires the section up. It starts when it is near the screen, and rests whenever it is off it. */
export function bench(root: HTMLElement, calm: boolean) {
  const stage = root.querySelector<HTMLElement>(".bench-stage")!;
  const canvas = stage.querySelector("canvas")!;
  const tabs = [...root.querySelectorAll<HTMLButtonElement>("[role=tab]")];
  const small = matchMedia("(max-width: 899px)").matches;
  const renderer = chip({ canvas, alpha: true });
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.toneMapping = ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.05;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFSoftShadowMap;
  renderer.setClearAlpha(0);
  const scene = new Scene();
  const env = new PMREMGenerator(renderer);
  scene.environment = env.fromScene(studio(), 0.02).texture;
  env.dispose();
  const camera = new PerspectiveCamera(30, 1, 0.02, 200);
  camera.layers.enable(CLEAR);
  // Phones do without the shade in the corners.
  const corners = small ? undefined : new Crevices(renderer);
  const picture = new Vector2();
  const sun = new DirectionalLight(0xfff1df, 2.5);
  sun.castShadow = true;
  sun.shadow.mapSize.setScalar(small ? 1024 : 2048);
  sun.shadow.radius = 4;
  scene.add(sun, sun.target);
  const rim = new DirectionalLight(0xcfe0ff, 1.1);
  scene.add(rim, rim.target);
  // The floor fades into the page, so the machine stands on it and not in a box.
  const floor = new Mesh(new CircleGeometry(1, 72).rotateX(-Math.PI / 2), new ShadowMaterial({ transparent: true }));
  floor.material.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, crevices);
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vR;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvR = position.xz;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vR; uniform sampler2D shade; uniform vec2 frame; uniform float deep;")
      .replace("#include <tonemapping_fragment>", "float lit = getShadowMask() * mix(1., texture2D(shade, gl_FragCoord.xy / frame).r, deep), rim = pow(smoothstep(1., .1, length(vR)), 1.6); gl_FragColor = vec4(mix(vec3(.0035, .003, .006), vec3(.036, .029, .056), lit), rim * mix(.92, .8, lit));\n#include <tonemapping_fragment>");
  };
  floor.receiveShadow = true;
  scene.add(floor);

  /* ---------- Machines, each built the first time it is asked for ---------- */
  const built = new Map<Name, Promise<Shown>>();
  let now: { is: Exhibit; shown?: Shown } = { is: exhibits[0]! };
  let latest: Moved | undefined;
  let clock = 0;
  const eye = { yaw: 0, pitch: 0, far: 1, at: new Vector3() };
  const want = { yaw: 0, pitch: 0, far: 1, at: new Vector3() };
  let sway = 0;
  let held = calm;
  const panelOf = (id: Name) => root.querySelector<HTMLElement>(`#bench-${id}`)!;
  const tags = [...stage.querySelectorAll<HTMLElement>("[data-of]")].map((el) => ({ el, text: el.querySelector("b")!, of: el.dataset.of as Name, at: new Vector3(...(JSON.parse(el.dataset.at!) as [number, number, number])), wide: 0, tall: 0, step: 0 }));
  const loop = stage.querySelector<SVGElement>(".loop");

  function aim(view: number, jump: boolean) {
    const v = now.is.views[view]!;
    want.yaw = v.yaw;
    want.pitch = v.pitch;
    want.far = v.far;
    want.at.set(...v.at);
    if (jump) {
      eye.yaw = v.yaw;
      eye.pitch = v.pitch;
      eye.far = v.far;
      eye.at.copy(want.at);
    }
    stage.classList.toggle("near", view > 0);
    for (const b of panelOf(now.is.id).querySelectorAll<HTMLElement>("[data-view]")) b.setAttribute("aria-pressed", String(Number(b.dataset.view) === view));
  }
  async function show(id: Name) {
    const is = exhibits.find((e) => e.id === id)!;
    if (now.shown) now.shown.group.visible = false;
    now = { is };
    latest = undefined;
    stage.classList.add("waiting");
    for (const t of tabs) {
      const on = t.dataset.machine === id;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
      panelOf(t.dataset.machine as Name).hidden = !on;
    }
    for (const t of tags) [t.el.hidden, t.wide, t.step] = [t.of !== id, 0, 0];
    if (loop) loop.toggleAttribute("hidden", id !== "compressor");
    held = calm;
    sway = 0;
    aim(0, true);
    const slider = panelOf(id).querySelector<HTMLInputElement>("[data-load]")!;
    load(slider);
    const run = RUNS[id];
    if (!built.has(id)) {
      built.set(id, Promise.all([facts(), machine(id, id === "cooler" ? (small ? 0.78 : 1) : small ? 1.2 : 1.5)]).then(([known, drawn]) => {
        const shown = run.build(drawn, known, small);
        shown.group.visible = false;
        scene.add(shown.group);
        // The driver compiles the shaders while the last machine, or the still, is on view.
        return renderer.compileAsync(shown.group, camera, scene).then(() => shown);
      }));
    }
    const shown = await built.get(id)!;
    if (now.is.id !== id) return;
    now.shown = shown;
    shown.group.visible = true;
    // Light, shadow and floor to the size of what stands there.
    const big = is.views[0]!.far * 0.42;
    const [cx, cy, cz] = is.views[0]!.at;
    // The furnace has a light of its own, so the studio's is turned down for it.
    const dim = run.dim ?? 1;
    [sun.intensity, rim.intensity, scene.environmentIntensity] = [2.5 * dim, 1.1 * dim, dim];
    sun.target.position.set(cx, cy, cz);
    sun.position.set(cx + big * 0.9, cy + big * 2.2, cz + big * 1.5);
    const c = sun.shadow.camera;
    c.left = c.bottom = -big * 1.15;
    c.right = c.top = big * 1.15;
    c.near = big * 0.4;
    c.far = big * 6;
    c.updateProjectionMatrix();
    sun.shadow.normalBias = big * 0.004;
    rim.target.position.copy(sun.target.position);
    rim.position.set(cx - big * 1.6, cy + big * 0.9, cz - big * 1.8);
    floor.position.set(cx, run.floor, cz);
    floor.scale.setScalar(big * 3.1);
    if (calm) {
      for (let i = 0; i < 6; i++) setTimeout(() => turn(performance.now()), i * 40);
    }
    wake();
  }

  /* ---------- Load ---------- */
  function load(slider: HTMLInputElement) {
    const at = Number(slider.value) / 100;
    slider.style.setProperty("--at", `${slider.value}%`);
    override({ [RUNS[now.is.id].sets]: at });
    if (calm) for (let i = 0; i < 6; i++) setTimeout(() => turn(performance.now()), i * 40);
  }

  /* ---------- Frame ---------- */
  let [width, height] = [0, 0];
  const p = new Vector3();
  function resize() {
    const box = stage.getBoundingClientRect();
    if (!box.width || !box.height) return;
    [width, height] = [box.width, box.height];
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, small ? 1.75 : 2));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    draw();
  }
  function draw() {
    if (!width || !now.shown || !latest) return;
    // Narrow screens stand further back, so the machine keeps its whole width.
    const fit = Math.max(1, 1.62 / camera.aspect);
    const yaw = eye.yaw + Math.sin(sway * 0.24) * 0.17;
    const far = eye.far * fit;
    camera.position.set(eye.at.x + Math.sin(yaw) * Math.cos(eye.pitch) * far, eye.at.y + Math.sin(eye.pitch) * far, eye.at.z + Math.cos(yaw) * Math.cos(eye.pitch) * far);
    camera.position.y = Math.max(camera.position.y, RUNS[now.is.id].floor + 0.05);
    camera.lookAt(eye.at);
    camera.near = far * 0.04;
    camera.far = far * 12;
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    corners?.look(scene, camera, renderer.getDrawingBufferSize(picture), Math.min(0.4, far * 0.055));
    renderer.render(scene, camera);
    names();
  }
  /** Puts each part's name over it: inside the frame, and on a longer leader where two names would meet. */
  function names() {
    const taken: [left: number, top: number, right: number, bottom: number][] = [];
    for (const t of tags) {
      if (t.of !== now.is.id) continue;
      if (!t.wide) [t.wide, t.tall] = [t.text.offsetWidth, t.text.offsetHeight];
      p.copy(t.at).project(camera);
      const [x, y] = [((p.x + 1) / 2) * width, ((1 - p.y) / 2) * height];
      const left = Math.max(6, Math.min(width - 6 - t.wide, x - t.wide / 2));
      const top = (step: number) => y - 14 - t.tall - step * (t.tall + 4);
      const free = (step: number, room: number) => taken.every(([l, u, r, d]) => left - room > r || left + t.wide + room < l || top(step) - room > d || top(step) + t.tall + room < u);
      // A name keeps its place while that is free, and comes down only when there is room to spare.
      if (!free(t.step, 2) || (t.step > 0 && free(t.step - 1, 9))) t.step = [0, 1, 2, 3].find((s) => free(s, 4)) ?? 0;
      taken.push([left, top(t.step), left + t.wide, top(t.step) + t.tall]);
      // The leader of a raised name runs behind the names below it.
      t.el.style.zIndex = String(4 - t.step);
      t.el.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`;
      t.text.style.setProperty("--dx", `${(left + t.wide / 2 - x).toFixed(1)}px`);
      t.text.style.setProperty("--up", `${t.step * (t.tall + 4)}px`);
    }
  }
  /** Pressure against volume in the head end of the right-hand cylinder, and where the gas is on it now. */
  function trace(m: Moved) {
    if (!loop || !m.indicator) return;
    const [ratio, n] = [COMP.crank / COMP.rod, m.indicator.length];
    const spot = (theta: number, bar: number) => {
      const x = COMP.crank * Math.cos(theta) + COMP.rod * Math.sqrt(1 - (ratio * Math.sin(theta)) ** 2);
      const swept = (COMP.crank + COMP.rod - x) / (2 * COMP.crank);
      return `${(30 + swept * 146).toFixed(1)} ${(104 - ((bar - 15) / 50) * 90).toFixed(1)}`;
    };
    const line = Array.from(m.indicator, (bar, i) => spot(((i + 0.5) / n) * TAU, bar));
    loop.querySelector(".line")!.setAttribute("d", `M${line.join("L")}Z`);
    const [cx, cy] = spot(m.pose[POSE.crank]!, m.pose[POSE.ends]! / BAR).split(" ");
    const dot = loop.querySelector("circle")!;
    dot.setAttribute("cx", cx!);
    dot.setAttribute("cy", cy!);
  }
  let told = 0;
  function moved(m: Moved, dt: number) {
    if (!now.shown) return;
    latest = m;
    now.shown.pose(m, dt);
    if (now.is.id === "compressor") trace(m);
    const t = performance.now();
    if (t - told > 140 || calm) {
      told = t;
      const out = panelOf(now.is.id).querySelectorAll("[data-read]");
      now.shown.read(m).forEach((v, i) => (out[i]!.textContent = typeof v === "number" ? v.toLocaleString("en-US") : v));
    }
    if (stage.classList.contains("waiting")) {
      stage.classList.remove("waiting");
      stage.classList.add("live");
    }
    if (calm) draw();
  }
  let frame = 0;
  let onScreen = false;
  const wake = () => {
    if (!frame && onScreen && now.shown && !document.hidden) frame = requestAnimationFrame(tick);
  };
  function tick(t: number) {
    frame = 0;
    const dt = Math.min(0.05, (t - clock) / 1000 || 0.016);
    clock = t;
    if (!held) sway += dt;
    const ease = 1 - Math.exp(-dt * 6);
    eye.yaw += (want.yaw - eye.yaw) * ease;
    eye.pitch += (want.pitch - eye.pitch) * ease;
    eye.far += (want.far - eye.far) * ease;
    eye.at.lerp(want.at, ease);
    if (!calm) turn(t);
    draw();
    const settled = Math.abs(want.yaw - eye.yaw) + Math.abs(want.pitch - eye.pitch) + Math.abs(want.far - eye.far) + want.at.distanceTo(eye.at) < 1e-3;
    if (!calm || !settled) wake();
  }
  watch({
    ask: () => {
      if (!onScreen || !now.shown) return undefined;
      const { shows, slow, flame } = RUNS[now.is.id];
      return { shows, slow, flame };
    },
    moved,
  });

  /* ---------- Hands ---------- */
  const touches = new Map<number, [number, number]>();
  let spread = 0;
  stage.addEventListener("pointerdown", (e) => {
    if ((e.target as Element).closest("button, input")) return;
    // The slow turn hands over where it is, without a jump.
    if (!held) {
      eye.yaw += Math.sin(sway * 0.24) * 0.17;
      want.yaw = eye.yaw;
      sway = 0;
      held = true;
    }
    touches.set(e.pointerId, [e.clientX, e.clientY]);
    canvas.setPointerCapture(e.pointerId);
    stage.classList.add("held");
  });
  stage.addEventListener("pointermove", (e) => {
    const was = touches.get(e.pointerId);
    if (!was) return;
    const [dx, dy] = [e.clientX - was[0], e.clientY - was[1]];
    touches.set(e.pointerId, [e.clientX, e.clientY]);
    if (touches.size === 2) {
      const [a, b] = [...touches.values()];
      const d = Math.hypot(a![0] - b![0], a![1] - b![1]);
      if (spread) zoom(spread / d);
      spread = d;
      return;
    }
    want.yaw -= dx * 0.006;
    // A finger that moves up or down scrolls the page.
    if (e.pointerType !== "touch") want.pitch = Math.max(-0.35, Math.min(1.35, want.pitch + dy * 0.005));
    wake();
  });
  const release = (e: PointerEvent) => {
    touches.delete(e.pointerId);
    spread = 0;
    if (!touches.size) stage.classList.remove("held");
  };
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"] as const) stage.addEventListener(type, release);
  const zoom = (by: number) => {
    const base = now.is.views[0]!.far;
    want.far = Math.max(base * 0.06, Math.min(base * 1.35, want.far * by));
    wake();
  };
  canvas.addEventListener("keydown", (e) => {
    const act: Record<string, () => void> = {
      ArrowLeft: () => (want.yaw -= 0.18), ArrowRight: () => (want.yaw += 0.18),
      ArrowUp: () => (want.pitch = Math.min(1.35, want.pitch + 0.12)), ArrowDown: () => (want.pitch = Math.max(-0.35, want.pitch - 0.12)),
      "+": () => zoom(0.85), "=": () => zoom(0.85), "-": () => zoom(1.18),
    };
    if (!act[e.key]) return;
    e.preventDefault();
    held = true;
    act[e.key]!();
    wake();
  });
  root.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLElement>("[data-machine],[data-view],[data-zoom]");
    if (!b) return;
    if (b.dataset.machine) void show(b.dataset.machine as Name).catch(off);
    else if (b.dataset.zoom) zoom(b.dataset.zoom === "in" ? 0.75 : 1.33);
    else {
      aim(Number(b.dataset.view), false);
      wake();
    }
  });
  root.querySelector("[role=tablist]")!.addEventListener("keydown", (e) => {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[(e as KeyboardEvent).key];
    if (!by) return;
    e.preventDefault();
    const i = tabs.findIndex((t) => t.getAttribute("aria-selected") === "true");
    const to = tabs[(i + by + tabs.length) % tabs.length]!;
    to.focus();
    void show(to.dataset.machine as Name).catch(off);
  });
  root.addEventListener("input", (e) => {
    const slider = e.target as HTMLInputElement;
    if ("load" in slider.dataset) load(slider);
  });
  const off = (error: unknown) => {
    stage.classList.remove("waiting", "live");
    root.classList.add("still");
    console.info("The cutaway machines are off:", error);
  };

  new ResizeObserver(resize).observe(stage);
  new IntersectionObserver(([e]) => {
    onScreen = e!.isIntersecting;
    clock = performance.now();
    if (!onScreen) override({});
    else if (now.shown) load(panelOf(now.is.id).querySelector<HTMLInputElement>("[data-load]")!);
    wake();
  }).observe(stage);
  document.addEventListener("visibilitychange", wake);
  const asked = tabs.find((t) => t.getAttribute("aria-selected") === "true")!.dataset.machine as Name;
  void show(asked).catch(off);
}
