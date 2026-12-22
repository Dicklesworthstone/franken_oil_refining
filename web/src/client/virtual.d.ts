declare module "virtual:figures" {
  import type { Figure } from "../figure";
  export const figures: Record<string, () => Promise<{ default: Figure | ((el: HTMLElement) => void) }>>;
}
