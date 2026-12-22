/** Data a figure needs without a request. The build keeps it here and writes it into the page; the browser reads it back. */
const kept = new Map<string, unknown>();
export const keep = (id: string, value: unknown) => void kept.set(id, value);
export const everything = () => Object.fromEntries(kept);
export function read<T>(id: string): T {
  if (!kept.has(id)) kept.set(id, JSON.parse(document.getElementById(`data-${id}`)!.textContent!));
  return kept.get(id) as T;
}
