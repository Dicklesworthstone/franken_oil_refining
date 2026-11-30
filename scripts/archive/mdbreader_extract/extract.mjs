// Extractor A for BD-004 (WK0-01): mdb-reader, a TypeScript/JavaScript reader of Access .mdb/.accdb files, pinned by
// scripts/archive/mdbreader_extract/package-lock.json and installed with `npm ci --ignore-scripts` into a tools dir.
// Run: node extract.mjs <tools dir holding node_modules/mdb-reader> <database> [table ...]
// Output, one JSON value per line on stdout (the same protocol as scripts/archive/jackcess_extract/Extract.java):
//   {"table": name, "columns": [[name, mdb-reader type], ...]}, then one JSON array per row,
//   then {"end": name, "rows": n, "declared_rows": table.rowCount}
//   {"table": name, "error": message}   when a table cannot be read (it is then unqualified, never guessed)
// Values: null; strings; integers, doubles and floats as JSON numbers (shortest round-trip, so nothing is rounded);
// non-finite numbers as "NaN" / "Infinity" / "-Infinity"; currency and numeric as mdb-reader's exact decimal strings;
// booleans; date/time as an ISO string with milliseconds (UTC, no zone shift); bigint as a decimal string; binary and
// OLE as "hex:" plus lowercase hex; anything else as {"other": type, "value": text}.
import { readFileSync } from "node:fs";
import { once } from "node:events";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [toolsDir, dbPath, ...only] = process.argv.slice(2);
const entry = join(toolsDir, "node_modules", "mdb-reader", "lib", "node", "index.js");
const MDBReader = (await import(pathToFileURL(entry).href)).default;
const out = process.stdout;
let pending = [];

async function emit(line, force = false) {
  pending.push(line);
  if (pending.length >= 2000 || force) {
    const chunk = pending.join("\n") + "\n";
    pending = [];
    if (!out.write(chunk)) await once(out, "drain");
  }
}

function val(type, v) {
  if (v === null || v === undefined) return null;
  switch (typeof v) {
    case "string":
    case "boolean":
      return v;
    case "number":
      // JSON.stringify(-0) is "0", so negative zero is sent as text to keep its sign
      return Number.isFinite(v) ? (Object.is(v, -0) ? "-0" : v) : String(v);
    case "bigint":
      return v.toString();
  }
  if (v instanceof Date) return Number.isNaN(v.getTime()) ? { other: "InvalidDate", value: String(v) } : v.toISOString();
  if (Buffer.isBuffer(v)) return "hex:" + v.toString("hex");
  return { other: type, value: Array.isArray(v) ? `${v.length} item(s)` : String(v) };
}

const reader = new MDBReader(readFileSync(dbPath));
const names = only.length ? only : [...reader.getTableNames()].sort();
for (const name of names) {
  try {
    const table = reader.getTable(name);
    const cols = table.getColumns();
    await emit(JSON.stringify({ table: name, columns: cols.map((c) => [c.name, c.type]) }));
    const rows = table.getData();
    for (const r of rows) await emit(JSON.stringify(cols.map((c) => val(c.type, r[c.name]))));
    await emit(JSON.stringify({ end: name, rows: rows.length, declared_rows: table.rowCount }));
  } catch (e) {
    await emit(JSON.stringify({ table: name, error: `${e && e.name}: ${e && e.message}` }));
  }
}
await emit("", true);
