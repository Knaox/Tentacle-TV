import { FOCUS_REST_MS } from "@tentacle-tv/tv-core";
import type { WallToldSource } from "./wallTold";

/**
 * La tête d'un mur sous une flèche tenue ou des appuis pressés (Android TV) : le
 * premier pas s'écrit aussitôt, les suivants se taisent, et le titre où l'on
 * s'arrête s'écrit dès que le focus se pose (tv-core `focus/focusRest`). Un titre
 * géant remis en page quatorze fois par seconde ne se lisait pas, et prenait les
 * images du défilement.
 */
export function settledTold(source: WallToldSource): WallToldSource {
  let shown = source.get();
  let changedAt = Number.NEGATIVE_INFINITY;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let leave: (() => void) | null = null;
  const listeners = new Set<() => void>();
  const show = () => {
    timer = null;
    shown = source.get();
    listeners.forEach((listener) => listener());
  };
  const changed = () => {
    const now = Date.now();
    const alone = now - changedAt >= FOCUS_REST_MS;
    changedAt = now;
    if (timer !== null) clearTimeout(timer);
    timer = null;
    if (alone) show();
    else timer = setTimeout(show, FOCUS_REST_MS);
  };
  return {
    get: () => shown,
    subscribe(listener) {
      if (listeners.size === 0) {
        shown = source.get();
        leave = source.subscribe(changed);
      }
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
        if (listeners.size > 0) return;
        leave?.();
        if (timer !== null) clearTimeout(timer);
        timer = null;
      };
    },
  };
}
