/**
 * Photographs the built site in Chrome: media/plant-*.webp and media/bench-*.webp, the stills that stand in for the 3D scenes until they are ready,
 * media/share/*.jpg, the link previews that cards.ts draws, and static/apple-touch-icon.png. Run `bun run build`, then
 * this, then build again to include them. `bun src/share.ts limits engine` photographs only those cards, and `bun src/share.ts stills` only the stills.
 */
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, normalize, resolve } from "node:path";
import { chromium } from "playwright-core";
import { cards } from "./cards";
import { film, mark } from "./layout";
import { benchStills, plantStills, type Still } from "./stills";

const root = resolve(import.meta.dir, "..");
const site = join(root, "out");
const dir = join(root, "media/share");
mkdirSync(dir, { recursive: true });
const only = process.argv.slice(2);
const stills = !only.length || only.includes("stills");
const deck = (await cards()).filter((c) => !only.length || only.includes(c.id));
if (!deck.length && !stills) throw Error(`No card is called ${only.join(" or ")}`);

const style = readFileSync(join(site, "index.html"), "utf8").match(/<link rel="stylesheet" href="([^"]+)"/)![1]!;
const extra = readFileSync(join(import.meta.dir, "cards.css"), "utf8");
const sheet = (body: string, css: string) => `<!doctype html><html lang="en"><meta charset="utf-8"><link rel="stylesheet" href="${style}"><style>${css}</style><body>${body}`;
const icon = sheet(`${film}<div class="tile">${mark}</div>`, "body{overflow:hidden}.tile{display:grid;place-items:center;width:180px;height:180px;background:radial-gradient(circle at 50% 42%,#2a1a3f,#0c0a13 78%)}.tile .mark{width:122px;height:122px}");
let art: Uint8Array | undefined;
const server = Bun.serve({
  port: 0,
  async fetch(request) {
    const { pathname, searchParams } = new URL(request.url);
    const page = (html: string) => new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
    if (pathname === "/art/plant.png") return new Response(art as BodyInit, { headers: { "content-type": "image/png" } });
    if (pathname === "/art/icon") return page(icon);
    const card = pathname.startsWith("/card/") && deck.find((c) => c.id === pathname.slice(6));
    if (card) return page(sheet(card.body, `:root{--h:${Number(searchParams.get("h"))}px}${extra}`));
    let file = normalize(join(site, pathname));
    if (!file.startsWith(site)) return new Response("no", { status: 403 });
    if (file.endsWith("/")) file += "index.html";
    return (await Bun.file(file).exists()) ? new Response(Bun.file(file)) : new Response("not found", { status: 404 });
  },
});
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const at = (path: string) => `http://localhost:${server.port}${path}`;

/** The 3D plant alone, once it has settled. */
async function plant(width: number, height: number, scale: number, css = "", still = false) {
  // A still shows the very moment at which the scene takes over, and with motion off that moment stays.
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale, reducedMotion: still ? "reduce" : "no-preference" });
  await page.goto(at("/"));
  await page.addStyleTag({ content: `.top,.hero-copy,.console,.fine,.strip,.labels,.why,.covers,.chapter,.asked,.last,.end{display:none!important}.stage{height:100vh!important;mask-image:none!important}.stage::after{display:none!important}.hero{padding:0!important;height:100vh}${css}` });
  await page.waitForSelector(".stage.live", { timeout: 15_000 });
  await page.waitForTimeout(2600);
  const shot = await page.screenshot({ type: "png" });
  await page.close();
  return shot;
}
/** The first cutaway machine alone. */
async function machine({ width, height }: Still) {
  const page = await browser.newPage({ viewport: { width: width + 40, height: height + 200 }, deviceScaleFactor: 2 });
  page.on("console", (m) => m.text().includes("machines are off") && console.error(m.text()));
  await page.goto(at("/#machines"));
  await page.addStyleTag({ content: `.bench-tags,.bench-stage .loop,.bench-zoom,.bench-hint{display:none!important}.bench-stage{position:fixed!important;inset:0 auto auto 0!important;width:${width}px!important;height:${height}px!important;max-height:none!important;aspect-ratio:auto!important;z-index:99;border-radius:0!important}` });
  await page.waitForSelector(".bench-stage.live", { timeout: 30_000 });
  await page.waitForTimeout(1500);
  const shot = await page.screenshot({ type: "png", clip: { x: 0, y: 0, width, height } });
  await page.close();
  return shot;
}
async function save(png: Uint8Array, path: string, ...how: string[]) {
  const run = Bun.spawn(["magick", "png:-", ...how, "-strip", join(root, path)], { stdin: png, stderr: "inherit" });
  if (await run.exited) throw Error(`${path} was not written`);
  const kb = statSync(join(root, path)).size / 1024;
  if (kb < 1 || kb > 300) throw Error(`${path} is ${Math.round(kb)} KB, and some apps drop previews over 300 KB`);
  console.log(path, `${Math.round(kb)} KB`);
}
async function photograph(id: string, h: number, file: string) {
  const page = await browser.newPage({ viewport: { width: 1200, height: h }, deviceScaleFactor: 2 });
  await page.goto(at(`/card/${id}?h=${h}`), { waitUntil: "networkidle" });
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const shot = await page.screenshot({ type: "png" });
  await page.close();
  await save(shot, `media/share/${file}.jpg`, "-filter", "Lanczos", "-resize", "50%", "-sampling-factor", "4:4:4", "-interlace", "JPEG", "-quality", "88");
}

/** Taken finer than it is kept, which smooths its edges. */
const smaller = (s: Still) => ["-filter", "Lanczos", "-resize", `${Math.round(s.width * s.dense)}x`, "-define", "webp:method=6", "-quality", "74"];
if (stills) {
  for (const s of plantStills) await save(await plant(s.width, s.height, 2, "", true), `media/${s.file}`, ...smaller(s));
  for (const s of benchStills) await save(await machine(s), `media/${s.file}`, ...smaller(s));
}
if (!only.length) {
  const page = await browser.newPage({ viewport: { width: 180, height: 180 }, deviceScaleFactor: 1 });
  await page.goto(at("/art/icon"), { waitUntil: "networkidle" });
  await save(await page.screenshot({ type: "png" }), "static/apple-touch-icon.png");
  await page.close();
}
for (const h of deck.length ? [630, 600] : []) {
  // The home card stands on a photograph of the plant itself, taken larger than the card so the plant fills it.
  if (deck.some((c) => c.id === "home")) art = await plant(1200, h, 2, `.stage{width:1236px!important;left:-14px!important;top:${h === 630 ? "0!important;height:calc(100vh + 8px)" : "-20px!important;height:calc(100vh + 20px)"}!important;right:auto!important}`);
  await Promise.all(deck.map((c) => photograph(c.id, h, h === 630 ? c.id : `${c.id}-wide`)));
}
const record = join(dir, "drawn.json");
const drawn = only.length && (await Bun.file(record).exists()) ? await Bun.file(record).json() : {};
for (const c of deck) drawn[c.id] = c.print;
writeFileSync(record, `${JSON.stringify(drawn, null, 2)}\n`);
await browser.close();
server.stop(true);
