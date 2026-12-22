/**
 * Checks the built site before it ships: every page has one h1 and a title, no template leaked
 * `undefined` or `NaN`, ids are unique, every in-page anchor has a target, and every local href or
 * src resolves to a built file, every page that can be shared has both of its cards at the right size, and no file
 * carries a path from the machine that built it.
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
const problems: string[] = [];

const walk = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : [path];
  });

const files = walk(out);
const pages = files.filter((f) => f.endsWith(".html"));
const local = (url: string) => !/^(?:[a-z]+:|\/\/|#|data:)/i.test(url);
const resolves = (url: string) => {
  const path = decodeURI(url.split(/[?#]/)[0]!);
  if (path === "" || path === "/") return existsSync(join(out, "index.html"));
  const target = join(out, path);
  return existsSync(target) && (statSync(target).isFile() || existsSync(join(target, "index.html")));
};

for (const page of pages) {
  const html = await Bun.file(page).text();
  const name = relative(out, page);
  // Script bodies are code and JSON: the checks below are about markup.
  const markup = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, "");
  const h1 = markup.match(/<h1\b/g)?.length ?? 0;
  if (h1 !== 1) problems.push(`${name}: ${h1} h1 elements`);
  if (!/<title>[^<]+<\/title>/.test(html)) problems.push(`${name}: no title`);
  for (const bad of ["undefined", "NaN", "[object Object]"]) {
    const text = markup.replace(/<[^>]+>/g, " ");
    if (new RegExp(`\\b${bad.replace(/[[\]]/g, "\\$&")}\\b`).test(text) || markup.includes(`="${bad}"`)) {
      problems.push(`${name}: "${bad}" in the markup`);
    }
  }
  const ids = [...markup.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!);
  const seen = new Set<string>();
  for (const id of ids) {
    if (seen.has(id)) problems.push(`${name}: duplicate id #${id}`);
    seen.add(id);
  }
  for (const [, url] of markup.matchAll(/\s(?:href|src)="([^"]+)"/g)) {
    if (url!.startsWith("#")) {
      if (url!.length > 1 && !seen.has(url!.slice(1))) problems.push(`${name}: anchor ${url} has no target`);
    } else if (local(url!) && !resolves(url!)) {
      problems.push(`${name}: ${url} does not resolve`);
    }
  }
}

/** A JPEG's width and height, from its frame header. */
function size(jpeg: Buffer): string {
  for (let i = 2; i < jpeg.length; i += 2 + jpeg.readUInt16BE(i + 2)) {
    const kind = jpeg[i + 1]!;
    if (kind >= 0xc0 && kind <= 0xcf && kind !== 0xc4 && kind !== 0xc8 && kind !== 0xcc) return `${jpeg.readUInt16BE(i + 7)}x${jpeg.readUInt16BE(i + 5)}`;
  }
  return "unknown";
}
const shown = new Set<string>();
for (const page of pages.filter((p) => !p.endsWith("404.html"))) {
  const markup = await Bun.file(page).text();
  const name = relative(out, page);
  for (const [tag, wants] of [["og:image", "1200x630"], ["twitter:image", "1200x600"]] as const) {
    const url = markup.match(new RegExp(`(?:property|name)="${tag}" content="https://[^/]+(/[^"]+\\?v=[^"]+)"`))?.[1];
    if (!url || !resolves(url)) {
      problems.push(`${name}: ${tag} is missing, or has no file or no hash`);
      continue;
    }
    const is = size(readFileSync(join(out, url.split("?")[0]!)));
    if (is !== wants) problems.push(`${name}: ${tag} is ${is}, not ${wants}`);
    if (shown.has(url)) problems.push(`${name}: ${tag} is another page's picture`);
    shown.add(url);
  }
  for (const tag of ["og:image:alt", "twitter:image:alt", "og:title", "og:description", "twitter:title"])
    if (!new RegExp(`(?:property|name)="${tag}" content="[^"]+"`).test(markup)) problems.push(`${name}: no ${tag}`);
}

// Nothing published may name the machine or the account that built it.
for (const file of files) {
  const found = readFileSync(file, "latin1").match(/\/(?:home|Users|Volumes|root)\/[\w.-]+\/|\/data\/(?:projects|tmp)\//);
  if (found) problems.push(`${relative(out, file)}: contains the build path ${found[0]}`);
}

for (const css of files.filter((f) => f.endsWith(".css"))) {
  // A data: URI carries its own internal references (an SVG filter's url(#n)): not files.
  const text = (await Bun.file(css).text()).replace(/url\((["'])data:[\s\S]*?\1\)/g, "");
  for (const [, url] of text.matchAll(/url\(["']?([^"')]+)["']?\)/g)) {
    if (local(url!) && !url!.startsWith("data:") && !resolves(url!.startsWith("/") ? url! : `/${relative(out, join(css, "..", url!))}`)) {
      problems.push(`${relative(out, css)}: ${url} does not resolve`);
    }
  }
}

if (problems.length) {
  console.error(problems.map((p) => `  ✗ ${p}`).join("\n"));
  console.error(`check: ${problems.length} problem${problems.length > 1 ? "s" : ""} in ${relative(root, out)}/`);
  process.exit(1);
}
console.log(`check: ${pages.length} pages, ${files.length} files, all links and ids resolve`);
