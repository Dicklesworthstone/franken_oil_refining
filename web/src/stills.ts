/**
 * The photographs that stand in for the 3D scenes until those are ready. A scene fades in over its photograph, so both have
 * to show the same view: `client/plant.ts` and `client/bench.ts` place their cameras by the shape of the window, and each
 * photograph here is taken in the shape that its windows have. The stylesheet crops it about the point the camera looks at.
 */
export interface Still {
  file: string;
  /** The windows that get it. The last one has none, and serves the rest. */
  media?: string;
  /** The size of the scene when it is taken [CSS px], and how many of its pixels are kept for each. */
  width: number;
  height: number;
  dense: number;
}
/** On a wide screen the scene grows with the window's height; on a narrow one the camera steps back, so each common width has its own. */
export const plantStills: Still[] = [
  { file: "plant-widest.webp", media: "(min-width: 1700px)", width: 2560, height: 940, dense: 1.2 },
  { file: "plant-1200.webp", media: "(min-width: 1100px) and (max-width: 1279px) and (max-aspect-ratio: 136/100)", width: 1200, height: 940, dense: 1.4 },
  { file: "plant-1366.webp", media: "(min-width: 1100px) and (max-width: 1409px) and (max-aspect-ratio: 149/100)", width: 1366, height: 940, dense: 1.4 },
  { file: "plant.webp", media: "(min-width: 1100px)", width: 1700, height: 940, dense: 1.35 },
  { file: "plant-1024.webp", media: "(min-width: 900px)", width: 1024, height: 920, dense: 1.6 },
  { file: "plant-820.webp", media: "(min-width: 761px)", width: 820, height: 920, dense: 1.6 },
  { file: "plant-430.webp", media: "(min-width: 408px)", width: 430, height: 860, dense: 2 },
  { file: "plant-390.webp", media: "(min-width: 376px)", width: 392, height: 860, dense: 2 },
  { file: "plant-360.webp", width: 360, height: 860, dense: 2 },
];
export const benchStills: Still[] = [
  { file: "bench.webp", media: "(min-width: 1100px)", width: 1728, height: 720, dense: 1.25 },
  { file: "bench-square.webp", width: 760, height: 760, dense: 1.4 },
];

export function still(all: Still[], cls: string, how: string): string {
  const last = all[all.length - 1]!;
  const size = (s: Still) => `width="${s.width}" height="${s.height}"`;
  return `<picture>${all.filter((s) => s.media).map((s) => `<source media="${s.media}" srcset="/media/${s.file}" ${size(s)}>`).join("")}<img class="${cls}" src="/media/${last.file}" alt="" ${size(last)} ${how}></picture>`;
}
