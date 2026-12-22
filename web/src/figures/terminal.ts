/** Runs the README's example programs in the page, with the arguments `cargo run --example` takes. */
import { program } from "../client/engine";
import { html } from "../format";
import { icon } from "../parts";

export interface Command {
  crate: string;
  name: string;
  args: string;
  says: string;
}
export const commands: Command[] = [
  { crate: "forl-world", name: "coker_campaign", args: "", says: "Run four coke drums, a pit and a crane" },
  { crate: "forl-flowsheet", name: "fcc_regenerator", args: "", says: "Crack oil and burn the coke off the catalyst" },
  { crate: "forl-flowsheet", name: "hydroprocessing_sulfur", args: "", says: "Clean a charge of oil and recover its sulfur" },
  { crate: "forl-flowsheet", name: "l0_conversion", args: "naphtha 0 2500000 225124", says: "Ask for one joule too many" },
  { crate: "forl-world", name: "blend_recipe", args: "40 7", says: "Search the tanks for a blend that passes" },
  { crate: "forl-world", name: "concurrent_dispatch", args: "", says: "Let three agents answer in one round" },
  { crate: "forl-world", name: "decided_dispatch", args: "on-time", says: "Act on a delayed tank reading" },
];
export const line = (c: Command) => `cargo run --locked -p ${c.crate} --example ${c.name}${c.args ? ` -- ${c.args}` : ""}`;

/** The panel as the build draws it: the first command and its real output. */
export const panel = (first: string) =>
  `<div class="term"><ul class="cmds">${commands
    .map((c, i) => `<li><button type="button" data-run="${i}"${i === 0 ? ' aria-pressed="true"' : ' aria-pressed="false"'}><b>${c.says}</b><code>${c.name}${c.args ? ` ${c.args}` : ""}</code></button></li>`)
    .join("")}</ul><div class="screen"><div class="prompt"><code><i>$</i> <span data-line>${html(line(commands[0]!))}</span></code><button type="button" class="chip" data-copy aria-label="Copy the command">${icon("copy")}<span>Copy</span></button></div><pre tabindex="0" aria-live="polite" role="region" aria-label="Program output" data-screen>${html(first)}</pre><p class="micro asis" data-status>Pick a program and it runs right here, on your machine.</p></div></div>`;

export default function mount(el: HTMLElement) {
  const screen = el.querySelector<HTMLElement>("[data-screen]")!;
  const status = el.querySelector<HTMLElement>("[data-status]")!;
  const shown = el.querySelector<HTMLElement>("[data-line]")!;
  let latest = 0;
  el.addEventListener("click", async (event) => {
    const target = event.target as HTMLElement;
    const copy = target.closest<HTMLElement>("[data-copy]");
    if (copy) {
      const label = copy.querySelector("span")!;
      try {
        await navigator.clipboard.writeText(shown.textContent!);
        label.textContent = "Copied";
      } catch {
        label.textContent = "Select it";
      }
      setTimeout(() => (label.textContent = "Copy"), 1600);
      return;
    }
    const button = target.closest<HTMLElement>("[data-run]");
    if (!button) return;
    const c = commands[Number(button.dataset.run)]!;
    const mine = ++latest;
    for (const b of el.querySelectorAll("[data-run]")) b.setAttribute("aria-pressed", String(b === button));
    shown.textContent = line(c);
    status.textContent = "Running…";
    const r = await program(c.name, c.args ? c.args.split(" ") : []);
    if (mine !== latest) return;
    screen.classList.toggle("refused", r.code !== 0);
    screen.textContent = r.failed ? "The program could not load. Check your connection and try again." : (r.stdout + r.stderr).trimEnd();
    screen.scrollTop = 0;
    status.textContent = r.failed ? "" : `Exit code ${r.code}${r.code ? ": refused, on purpose" : ""}. Ran on your machine in ${r.ms < 1 ? "under 1" : Math.round(r.ms)} ms.`;
  });
}
