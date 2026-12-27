/**
 * Puts the months that the page offers into `data/month.json`, from what `refinery_month` printed on a build host: `bun src/game.ts FOLDER`.
 * The folder holds the program's `help.txt`, its `hours.tsv` (`refinery_month keep`), `settings.jsonl` (`refinery_month settings A B C`), a `first.jsonl`
 * with the play that the page opens with (`--hours hours.tsv play 1 30 alone`, with `first.txt` said to it), for each month a `silent-N.jsonl`, in which somebody said nothing: its prices, and what the other managers earned,
 * and `proof.jsonl` (`refinery_month proof 1 30 20`), from which the page's months go into `data/proof.jsonl`.
 */
import { copyFileSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import fig, { type Ended, type Game, type Morning, recipes, told, words } from "./figures/month";
import { HOURS, told as lines } from "./month";
import { PROOFS } from "./second";

const from = resolve(process.argv[2]!);
const to = resolve(import.meta.dir, "../data");
const text = (file: string) => readFileSync(join(from, file), "utf8");

/** The program's own help names the usual prices. */
const listed = /in dollars a ton: ([^.\n]+)\./.exec(text("help.txt"))?.[1];
if (!listed) throw Error("The help no longer lists the usual prices");
const usual = Object.fromEntries(
  listed.split(", ").map((item) => {
    const [, name, dollars] = /^(\S+) (\d+)$/.exec(item) ?? [];
    if (!name) throw Error(`No price in "${item}"`);
    return [name, Number(dollars)];
  }),
);

const settings = lines(text("settings.jsonl"));
const refused: Record<string, string> = {};
for (const [setting] of recipes) {
  const answer = settings.find((s) => s.setting === setting);
  if (!answer) throw Error(`Nobody asked the program for ${setting}`);
  if (answer.refused) refused[setting] = answer.refused.replace(/^HYDROTREATER/, "The hydrotreater");
}

const months = readdirSync(from)
  .map((file) => /^silent-(\d+)\.jsonl$/.exec(file)?.[1])
  .filter((n) => n !== undefined)
  .map(Number)
  .sort((a, b) => a - b);
let opening: Game["opening"] | undefined;
const short = ({ manager, earned_usd, most_usd, luck_usd, hours, missing_nmol, missing_j }: Ended): Ended => ({ manager, earned_usd, most_usd, luck_usd, hours, missing_nmol, missing_j });
const known = months.map((month) => {
  const all = lines(text(`silent-${month}.jsonl`));
  const { mornings, you, others } = told(all);
  if ((you as any).month !== month) throw Error(`silent-${month}.jsonl is another month`);
  opening ??= all[0];
  if (JSON.stringify(all[0]) !== JSON.stringify(opening)) throw Error(`Month ${month} opens another refinery`);
  return { month, prices: mornings.map((m) => m.usd_a_ton), others: others.map(short) };
});
const played = text("first.jsonl");
const first = told(lines(played));
const game: Game = {
  opening: opening!,
  usual,
  refused,
  months: known,
  first: { mornings: first.mornings.map(({ day, tank_tons, usd_a_ton, hours_run }): Morning => ({ day, tank_tons, usd_a_ton, hours_run })), you: short(first.you) },
  print: new Bun.CryptoHasher("sha256").update(played).digest("hex"),
};
// The play that the page opens with has to be the one that its controls show.
const month = known.find((m) => m.month === fig.start.month)!;
if (words(game, month, fig.start) !== text("first.txt")) throw Error("first.txt has other commands than the page's opening ones");
writeFileSync(join(to, "month.json"), `${JSON.stringify(game)}\n`);
copyFileSync(join(from, HOURS), join(to, HOURS));
const written = text(PROOFS).split("\n");
const proofs = months.map((month) => written.find((line) => line.startsWith(`{"proof":${month},`)) ?? `no proof for month ${month}`);
if (!proofs.every((line) => line.startsWith("{"))) throw Error(proofs.find((line) => !line.startsWith("{")));
writeFileSync(join(to, PROOFS), `${proofs.join("\n")}\n`);
console.log(`${known.length} months, ${Object.keys(refused).length} settings refused`);
