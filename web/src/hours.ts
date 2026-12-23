/**
 * The real year of weather, hour by hour: NOAA's reports from Lake Charles Regional Airport, as `data/weather.py` keeps
 * them. The page and its build read an hour through here, so that both fill a missed report the same way.
 */
export interface Year {
  /** The hour that the page opens with. */
  opening: { utc: string; report: string };
  /** When the year starts, and what one of each field's numbers has been multiplied by. */
  year: {
    from: string;
    scale: Record<Field, number>;
    /** Height of the sun in each hour [degrees], which the build adds. */
    sun?: number[];
  } & Record<Field, (number | null)[]>;
}
type Field = "temperature" | "dew_point_temperature" | "sea_level_pressure" | "wind_direction" | "wind_speed" | "visibility" | "precipitation" | "cloud" | "cloud_base";

/** One hour as the physics asks for it. */
export interface Hour {
  unix: number;
  celsius: number;
  dew: number;
  hpa: number;
  wind: number;
  /** Where the wind comes from [° from north]. */
  from: number;
  cover: number;
  base: number;
  sight: number;
  rain: number;
}
export const HOURS = 8760;
/** The station reports at so many minutes past each hour. */
const PAST = 53;
/** How long a wet slab can remember: the hours whose rain and sun decide what stands on it now. */
const MEMORY = 48;

/** The last value that was reported at or before an hour, or the first one after it when the year has only begun. */
function reported(y: Year, field: Field, i: number, or: number): number {
  const all = y.year[field];
  for (let j = i; j >= 0; j--) if (all[j] !== null && all[j] !== undefined) return all[j]! / y.year.scale[field];
  for (let j = i; j < all.length; j++) if (all[j] !== null && all[j] !== undefined) return all[j]! / y.year.scale[field];
  return or;
}
export function hourAt(y: Year, i: number): Hour {
  const cover = reported(y, "cloud", i, 0);
  return {
    unix: Date.parse(`${y.year.from}Z`) / 1000 + i * 3600 + PAST * 60,
    celsius: reported(y, "temperature", i, 20),
    dew: reported(y, "dew_point_temperature", i, 10),
    hpa: reported(y, "sea_level_pressure", i, 1013),
    wind: reported(y, "wind_speed", i, 3),
    from: reported(y, "wind_direction", i, 180),
    cover,
    // A clear sky reports no base, and the last one that was reported is not this hour's.
    base: y.year.cloud_base[i] ? y.year.cloud_base[i]! / y.year.scale.cloud_base : 1500,
    sight: reported(y, "visibility", i, 16.093) * 1000,
    // Rain is what fell, not what fell last.
    rain: (y.year.precipitation[i] ?? 0) / y.year.scale.precipitation,
  };
}
/** The two days up to an hour, seven numbers each, for `wet_slab` in `motion/src/lib.rs`. */
export function before(y: Year, i: number): number[] {
  return Array.from({ length: Math.min(MEMORY, i + 1) }, (_, j) => hourAt(y, i - Math.min(MEMORY, i + 1) + 1 + j))
    .flatMap((h) => [h.unix, h.celsius, h.dew, h.hpa, h.wind, h.cover, h.rain]);
}
/** Which hour of the year a time falls in. */
export const indexOf = (y: Year, utc: string) => Math.floor((Date.parse(`${utc}Z`) - Date.parse(`${y.year.from}Z`)) / 3_600_000);

/* ---------- An hour in words ---------- */
const clock = new Intl.DateTimeFormat("en-US", { timeZone: "America/Chicago", year: "numeric", month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
/** The local date and time, as the clock on the control room's wall shows them. */
export function wall(h: Hour): { date: string; time: string } {
  // Browsers join the parts in their own ways, so they are joined here.
  const part = Object.fromEntries(clock.formatToParts(h.unix * 1000).map((p) => [p.type, p.value]));
  return { date: `${part.month} ${part.day}, ${part.year}`, time: `${part.hour}:${part.minute} ${part.dayPeriod!.toLowerCase()}` };
}
export const when = (h: Hour) => `${wall(h).date}, ${wall(h).time}`;
const WINDS = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];
const signed = (n: number) => String(Math.round(n) || 0).replace("-", "−");
export const warmth = (h: Hour) => `${signed(h.celsius * 1.8 + 32)} °F (${signed(h.celsius)} °C)`;
/** Wind and sky in a line. Rates of rain are the National Weather Service's, and mist and fog are the METAR's own bounds. */
export function weather(h: Hour): string {
  const wind = h.wind < 0.3 ? "calm" : `${Math.round(h.wind * 2.23694)} mph ${WINDS[Math.round(h.from / 45) % 8]} wind`;
  const sky = h.rain > 7.6 ? "heavy rain" : h.rain > 2.5 ? "rain" : h.rain > 0 ? "light rain" : h.cover === 0 ? "clear" : h.cover < 0.3 ? "a few clouds" : h.cover < 0.5 ? "scattered clouds" : h.cover < 0.99 ? "broken clouds" : "overcast";
  const damp = h.celsius - h.dew < 3;
  const sight = h.sight < 1000 ? "fog" : h.sight < 9_700 && !h.rain ? (damp ? "mist" : "haze") : "";
  return [wind, sky, sight].filter(Boolean).join(", ");
}
export const says = (h: Hour) => `${warmth(h)}, ${weather(h)}`;

/* ---------- The year as a map: a column for each day, a row for each hour of standard time ---------- */
/** The record starts at midnight in Greenwich, which is six in the evening in Louisiana. */
const EVENING = 18;
export const COLUMNS = Math.ceil((HOURS + EVENING) / 24);
export const cell = (i: number): [column: number, row: number] => [Math.floor((i + EVENING) / 24), (i + EVENING) % 24];
export const indexAt = (column: number, row: number) => Math.max(0, Math.min(HOURS - 1, column * 24 + row - EVENING));
