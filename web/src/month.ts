/** How the page talks to `refinery_month`, FORL's month at the refinery: command-line arguments and a manager's lines go in, lines of JSON come out. */
export const DAYS = 30;
/** The refinery's hours, settled beforehand on a build host by the same program (`refinery_month keep`). It makes each one's digest again before it uses it. */
export const HOURS = "hours.tsv";

/** Who else plays the month, in the program's own order. The two that plan take nearly all of the time, so each has a part of the work to itself. */
export const OTHERS = [
  ["idle", "usual", "follows the prices", "waits for a price", "plans ahead"],
  ["cheats and knows all"],
];
/** A play as the program takes it. `part` 0 is the visitor's play with its proved ceiling, and the later ones are the `OTHERS`, who need no words. Without a part the program stops at the visitor's own result. */
export const asked = ({ month, words = "", part }: { month: number; words?: string; part?: number }) => {
  const [hours, size] = [["--hours", `/data/${HOURS}`], [String(month), String(DAYS)]];
  if (part) return { args: [...hours, "managers", ...size, ...OTHERS[part - 1]!], stdin: "" };
  return { args: [...hours, "play", ...size, part === 0 ? "ceiling" : "alone"], stdin: words };
};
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
