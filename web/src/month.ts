/** How the page talks to `refinery_month`, FORL's month at the refinery: command-line arguments and a manager's lines go in, lines of JSON come out. */
export const DAYS = 30;
/** The refinery's hours, settled beforehand on a build host by the same program (`refinery_month keep`). It makes each one's digest again before it uses it. */
export const HOURS = "hours.tsv";

/** One play. Without `all` the program stops at the visitor's own result; with it, it also plays the other managers and proves the ceiling. */
export const asked = ({ month, words, all }: { month: number; words: string; all: boolean }) => ({
  args: ["--hours", `/data/${HOURS}`, "play", String(month), String(DAYS), ...(all ? [] : ["alone"])],
  stdin: words,
});
/** What the settled hours would have earned at each month's real prices. */
export const past = () => ({ args: ["--hours", `/data/${HOURS}`, "history"], stdin: "" });
export function answered(o: { code: number; stdout: string; stderr: string }) {
  if (o.code !== 0) return { ok: false, error: o.stderr.trim().split("\n").at(-1) };
  return { ok: true, lines: told(o.stdout) };
}
export const told = (text: string): any[] =>
  text
    .split("\n")
    .filter((line) => line.startsWith("{"))
    .map((line) => JSON.parse(line));
