/** The hour that the plant stands in: what it is like, what the plant does in it, and the year of hours to pick from. `client/year.ts` runs it. */
import { normal } from "./figures/plant";
import { cell, COLUMNS, hourAt, HOURS, wall, warmth, weather, when } from "./hours";
import { icon } from "./parts";
import { reads } from "./readings";
import { balanceAt, landmarks, opened, year } from "./twin";

const all = Array.from({ length: HOURS }, (_, i) => hourAt(year, i));
const [low, high] = [Math.min(...all.map((h) => h.celsius)), Math.max(...all.map((h) => h.celsius))];
const both = (c: number) => `${String(Math.round(c * 1.8 + 32)).replace("-", "−")} °F`;

/** The first of each month, as a share of the way along the map. */
const months = (() => {
  const name = new Intl.DateTimeFormat("en-US", { timeZone: "Etc/GMT+6", month: "short" });
  const found: [string, number][] = [];
  for (let i = 0; i < HOURS; i++) {
    const [column, row] = cell(i);
    if (row !== 12) continue;
    const at = new Date(all[i]!.unix * 1000 - 6 * 3_600_000);
    if (at.getUTCDate() === 1) found.push([name.format(all[i]!.unix * 1000), column / COLUMNS]);
  }
  return found;
})();

export function hourbar(): string {
  const h = hourAt(year, opened);
  const [column, row] = cell(opened);
  const { date, time } = wall(h);
  const slide = (what: "day" | "clock", label: string, reading: string, max: number, value: number) =>
    `<label class="ctl range"><span class="ctl-top"><span>${label}</span><output data-${what}-reads>${reading}</output></span><input type="range" data-${what} min="0" max="${max}" step="1" value="${value}" aria-valuetext="${when(h)}" style="--at:${(value / max) * 100}%"></label>`;
  return `<div class="hour" data-at="${opened}" data-low="${low}" data-high="${high}">
<div class="hour-now" aria-live="polite"><p class="hour-when">${icon("clock")}<b data-when>${when(h)}</b><span data-warmth>${warmth(h)}</span><span data-sky>${weather(h)}</span></p><p class="hour-air" data-air>${reads(balanceAt(normal))}</p></div>
<div class="presets" role="group" aria-label="Put the plant in another hour of the year">${landmarks
    .map(([name, i]) => `<button type="button" class="chip" data-hour="${i}" aria-pressed="${i === opened}">${name}</button>`)
    .join("")}<button type="button" class="chip all" data-year aria-expanded="false" aria-controls="year-of-hours">${icon("chart")}Pick any hour</button></div>
<div class="year" id="year-of-hours" hidden>
<div class="year-key"><p>A year of weather at Lake Charles, Louisiana, as its airport reported it. Pick an hour and the plant stands in it.</p><p class="year-ramp"><span>${both(low)}</span><i aria-hidden="true"></i><span>${both(high)}</span><span class="sunline"><i aria-hidden="true"></i>sunrise and sunset</span></p></div>
<div class="year-plot"><ol class="year-hours" aria-hidden="true"><li style="top:0">midnight</li><li style="top:25%">6 am</li><li style="top:50%">noon</li><li style="top:75%">6 pm</li></ol><div class="year-map"><canvas role="img" aria-label="Temperature in every hour of the year from December 2025 to November 2026: a column for each day and a row for each hour"></canvas><i class="year-here" aria-hidden="true"></i><p class="year-tip" hidden></p></div><ol class="year-months" aria-hidden="true">${months.map(([name, at]) => `<li style="left:${(at * 100).toFixed(2)}%">${name}</li>`).join("")}</ol></div>
<div class="year-dials">${slide("day", "Day", date, COLUMNS - 1, column)}${slide("clock", "Hour", time, 23, row)}</div>
</div></div>`;
}
