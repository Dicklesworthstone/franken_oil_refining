/** Builds the site into out/: the engines, the scripts, the page with every figure already drawn, and its files. */
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { dist, hours, names, proofs } from "./engine";
import { cards } from "./cards";
import { home } from "./home";
import { before, hourAt } from "./hours";
import { chapters, origin, repo, shell, type Share } from "./layout";
import { icon } from "./parts";
import { plant, print } from "./plant3d/light";
import { opened, year } from "./twin";

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
rmSync(out, { recursive: true, force: true });
function emit(path: string, data: string | Uint8Array) {
  const to = join(out, path);
  mkdirSync(dirname(to), { recursive: true });
  writeFileSync(to, data);
}
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);

/* ---------- Engines ---------- */
// Content-hashed, so a deploy can never pair a page with another version's engine.
const wasm: Record<string, string> = {};
for (const name of names) {
  const file = join(dist, `${name}.wasm`);
  if (!existsSync(file)) throw Error(`${file} is missing: run \`bun run wasm\` first.`);
  const bytes = readFileSync(file);
  emit((wasm[name] = `/wasm/${name}.${hash(bytes)}.wasm`), bytes);
}

/* ---------- Styles ---------- */
const css = readFileSync(join(root, "src/site.css"), "utf8");
const style = `/site.${hash(css)}.css`;
emit(style, css);

/* ---------- Scripts ---------- */
// The page is drawn first, because it says which figures the browser will need.
const page = await home();
const figures = [...new Set([...page.body.matchAll(/data-fig="([a-z]+)"/g)].map((m) => m[1]!))];
const built = async (entry: string, define: Record<string, string> = {}) => {
  const figureDir = join(root, "src/figures");
  const result = await Bun.build({
    entrypoints: [join(root, entry)],
    target: "browser",
    format: "esm",
    splitting: true,
    minify: true,
    naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
    define,
    plugins: [
      {
        name: "figures",
        setup(b) {
          b.onResolve({ filter: /^virtual:figures$/ }, () => ({ path: "virtual:figures", namespace: "figures" }));
          b.onLoad({ filter: /.*/, namespace: "figures" }, () => ({
            contents: `export const figures = {${figures.map((n) => `${JSON.stringify(n)}: () => import(${JSON.stringify(join(figureDir, `${n}.ts`))})`).join(",")}};`,
            loader: "js",
          }));
        },
      },
    ],
  });
  if (!result.success) throw new AggregateError(result.logs, `${entry} did not bundle`);
  let path = "";
  for (const file of result.outputs) {
    const at = `/assets/${file.path.replace(/^\.?\//, "")}`;
    if (file.kind === "entry-point") path = at;
    emit(at, new Uint8Array(await file.arrayBuffer()));
  }
  return path;
};
// The 3D plant: its physics, and the light that was traced for it. Light for an older plant would lie in the wrong places.
const physics = readFileSync(join(root, "motion/dist/forl_web_motion_bg.wasm"));
const motion = `/wasm/motion.${hash(physics)}.wasm`;
emit(motion, physics);
const traced = readFileSync(join(root, "media/plant-light.gz"));
if (JSON.parse(readFileSync(join(root, "media/plant-light.json"), "utf8")).print !== print(plant().shape)) throw Error("The 3D plant has changed since its light was traced: run `bun run light` first.");
const light = `/assets/light-${hash(traced)}.gz`;
emit(light, traced);
// The real year of weather, and the hour of it that the page opens with.
const air = JSON.stringify(year);
const weather = `/data/weather-${hash(air)}.json`;
emit(weather, air);
// How the rings of catalyst lie in one tube of the steam reformer. Only who opens that machine needs it.
const poured = readFileSync(join(root, "data/rings.bin"));
const rings = `/data/rings-${hash(poured)}.bin`;
emit(rings, poured);
const settled = readFileSync(hours);
const refinery = `/data/hours-${hash(settled)}.tsv`;
emit(refinery, settled);
const proof = readFileSync(proofs);
const proven = `/data/proof-${hash(proof)}.jsonl`;
emit(proven, proof);
const opening = { hour: hourAt(year, opened), before: before(year, opened) };
const worker = await built("src/client/worker.ts");
const shop = await built("src/client/shop.ts");
const client = await built("src/client/home.ts", {
  WORKER_URL: JSON.stringify(worker), WASM: JSON.stringify(wasm), SHOP_URL: JSON.stringify(shop), MOTION_WASM: JSON.stringify(motion), PLANT_LIGHT: JSON.stringify(light),
  OPENING: JSON.stringify(opening), WEATHER: JSON.stringify(weather), RINGS_URL: JSON.stringify(rings), HOURS_URL: JSON.stringify(refinery), PROOFS_URL: JSON.stringify(proven),
});

/* ---------- Pages ---------- */
const js = `<script>document.documentElement.classList.add("js")</script>`;
const head = `${js}<link rel="stylesheet" href="${style}"><link rel="modulepreload" href="${client}"><script type="module" src="${client}" onerror="document.documentElement.classList.remove('js')"></script>`;
/** A picture's address carries its own hash, so a changed card is never served from a platform's cache. */
const deck = await cards();
const record = join(root, "media/share/drawn.json");
const drawn: Record<string, string> = existsSync(record) ? JSON.parse(readFileSync(record, "utf8")) : {};
const stale = deck.filter((c) => drawn[c.id] !== c.print).map((c) => c.id);
if (stale.length) console.warn(`Share cards out of date: ${stale.join(", ")}. Run \`bun run share\`, then build again.`);
const pictured = (id: string): Share | undefined => {
  const at = (file: string) => {
    const path = join(root, "media/share", file);
    return existsSync(path) ? `/media/share/${file}?v=${hash(readFileSync(path))}` : undefined;
  };
  const [og, wide] = [at(`${id}.jpg`), at(`${id}-wide.jpg`)];
  return og && wide ? { og, wide, alt: deck.find((c) => c.id === id)!.alt } : undefined;
};
const description = "Distill real crude, beat a planner that proves its answers, and put an AI agent on shift. An open-source refinery in pure Rust that counts every atom and runs in your browser.";
emit("index.html", shell({ path: "/", title: "FrankenOilRefining: the whole refinery, down to the last atom",description, head, share: pictured("home"), ...page }));
// Each chapter has an address of its own: the same page, opened there, with that chapter's words and picture when shared.
for (const c of chapters) emit(`${c.id}/index.html`, shell({ path: `/${c.id}/`, title: `${c.title} · FrankenOilRefining`, description: c.description, head, share: pictured(c.id), ...page }));
emit(
  "404.html",
  shell({
    path: "/404/",
    title: "Page not found · FrankenOilRefining",
    description: "This page isn’t on franken-refining.com.",
    head,
    body: `<section class="missing"><div class="wrap"><p class="kicker"><b>404</b>Refused</p><h1>This page isn’t <em class="g">in the plan.</em></h1><p class="lede">The link may be old, or the address may have a typo.</p><div class="cta"><a class="btn go" href="/">Go to the home page${icon("right")}</a><a class="btn" href="${repo}">Look on GitHub${icon("out")}</a></div></div></section>`,
  }),
);

/* ---------- Files ---------- */
cpSync(join(root, "static"), out, { recursive: true });
cpSync(join(root, "media"), join(out, "media"), { recursive: true, filter: (f) => !/\.(json|gz)$/.test(f) });
for (const [font, pkg, file] of [
  ["inter-latin", "inter", "inter-latin-opsz-normal"],
  ["mono-latin", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`fonts/${font}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  emit(`fonts/${pkg}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
const fraunces = join(root, "node_modules/@fontsource/fraunces");
emit("fonts/fraunces-italic.woff2", readFileSync(join(fraunces, "files/fraunces-latin-500-italic.woff2")));
emit("fonts/fraunces-license.txt", readFileSync(join(fraunces, "LICENSE")));
emit("sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${origin}/</loc></url></urlset>`);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
const guarded = "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  X-Frame-Options: DENY\n";
emit("_headers", guarded + ["/assets/*", "/fonts/*", "/wasm/*", "/site.*"].map((p) => `${p}\n  Cache-Control: public, max-age=31536000, immutable\n`).join("") + "/media/*\n  Cache-Control: public, max-age=86400\n");
console.log(`Built ${out}: ${names.length} engines, ${chapters.length + 2} pages, client ${client}.`);
