/**
 * One interactive figure. The build renders it once, from a real engine reply, so the page is complete before any
 * script runs; the browser then renders the same functions again whenever a control moves.
 */
export interface Reply {
  ok: boolean;
  error?: string;
  ms?: number;
  refused?: { code: number | null; why: string };
  [key: string]: any;
}
export type Call = (op: string, request?: Record<string, unknown>) => Promise<Reply>;
export type State = Record<string, string | number | boolean>;

export interface Figure<S extends State = any, D = any> {
  start: S;
  /**
   * `note` shows progress on a long job, where the figure has a `data-note`. A figure that starts a job beside its answer calls `redo` when that job
   * has ended, and is asked again.
   */
  load(state: S, call: Call, note?: (text: string) => void, redo?: () => void): Promise<D>;
  /** The controls: drawn once. */
  controls?(state: S): string;
  /** The finding, in a line: the figure's own headline, rewritten with every result. */
  say?(state: S, data: D): string;
  /** The result: drawn at build time, then again on every change. */
  view(state: S, data: D): string;
}
