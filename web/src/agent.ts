/**
 * Puts the month that an AI agent played into `data/agent.json`: `bun src/agent.ts STREAM.jsonl MONTH`.
 * STREAM is what `claude -p --output-format stream-json` printed while the agent had the three tools of `scripts/play/refinery_mcp.py` and nothing else.
 * Every order that counted, what the agent said before it and what the month told it at the end are taken from there, word for word.
 * Then the page's own engine plays the orders again. It has to reach the agent's dollars, and the fingerprint that it finds goes beside the agent's.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { month as play } from "./engine";
import { type Agent, type Day, orders } from "./figures/agent";
import { told as lines } from "./month";

const [stream, month] = process.argv.slice(2);
if (!stream || !month) throw Error("bun src/agent.ts STREAM.jsonl MONTH");
/** `claude-sonnet-5-6` is Claude Sonnet 5.6. */
function called(id: string) {
  const [, name, a, b] = /^claude-([a-z]+)-(\d+)-(\d+)/.exec(id) ?? [];
  if (!name) throw Error(`Which model is "${id}"?`);
  return `Claude ${name[0]!.toUpperCase()}${name.slice(1)} ${a}.${b}`;
}

const calls = new Map<string, { name: string; input: any }>();
const days: Day[] = [];
let [said, tried, refused] = ["", 0, 0];
let [end, model]: any[] = [];
for (const line of readFileSync(resolve(stream), "utf8").split("\n")) {
  if (!line.startsWith("{")) continue;
  const { message } = JSON.parse(line);
  model = message?.model ?? model;
  const content = message?.content;
  if (!Array.isArray(content)) continue;
  for (const part of content) {
    if (part.type === "text" && !end) said = part.text.trim();
    if (part.type === "tool_use") calls.set(part.id, { name: part.name.replace("mcp__refinery__", ""), input: part.input });
    if (part.type !== "tool_result") continue;
    const { name, input } = calls.get(part.tool_use_id)!;
    const text = typeof part.content === "string" ? part.content : part.content.map((item: any) => item.text ?? "").join("");
    if (name === "refinery_begin" && (Number(input.number) !== Number(month) || !JSON.parse(text).morning)) throw Error(`The agent began another month: ${JSON.stringify(input)}`);
    if (name === "refinery_try") tried += input.settings.length;
    if (name !== "refinery_day") continue;
    const told = JSON.parse(text);
    if (told.error) {
      refused++;
      continue;
    }
    if (told.day_done !== days.length) throw Error(`Day ${told.day_done} came after day ${days.length - 1}`);
    const sell = Object.fromEntries(Object.entries((input.sell ?? {}) as Record<string, number>).filter(([, tons]) => tons > 0));
    days.push({ ...(said && { said }), ...(input.run && { run: input.run }), sell });
    said = "";
    if (told.over) end = told.you;
  }
}
if (!end) throw Error("The month has no end");
const agent: Agent = { model: called(model), month: Number(month), tried, refused, days, earned_usd: end.earned_usd, world: end.world, again: "" };
const replay = await play({ month: agent.month, words: orders(agent) });
const you = lines(replay.stdout).find((line) => line.manager === "you");
if (you?.earned_usd !== agent.earned_usd) throw Error(`The orders earn ${you?.earned_usd} dollars here, and earned the agent ${agent.earned_usd}: ${replay.stderr}`);
agent.again = you.world;
writeFileSync(join(import.meta.dir, "../data/agent.json"), `${JSON.stringify(agent)}\n`);
console.log(`${days.length} days, ${tried} settings asked for, ${refused} mornings refused, ${end.earned_usd} dollars, ${agent.again === agent.world ? "the same fingerprint" : "another fingerprint than the agent's"} today`);
