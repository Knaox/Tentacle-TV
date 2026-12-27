/**
 * Un doigt est posé sur l'écran : une relecture attend qu'il se lève, sinon l'élément qu'il tient pourrait changer de
 * place, ou partir, en plein geste. Au plus tard après `PATIENCE` : un évènement perdu ne fige pas la page.
 */
const PATIENCE = 4000;

let since: number | null = null;
const waiting = new Set<() => void>();

function release(): void {
  since = null;
  const ready = [...waiting];
  waiting.clear();
  ready.forEach((apply) => apply());
}

/** À étaler sur la vue racine d'une page d'extension. */
export const HOLD = {
  onTouchStart: () => { since = Date.now(); },
  onTouchEnd: release,
  onTouchCancel: release,
} as const;

/** Tout de suite, ou au lever du doigt ; rend de quoi y renoncer. */
export function whenReleased(apply: () => void, now = Date.now()): () => void {
  if (since === null || now - since > PATIENCE) {
    apply();
    return () => undefined;
  }
  waiting.add(apply);
  const timer = setTimeout(() => { if (waiting.delete(apply)) apply(); }, PATIENCE - (now - since));
  return () => { clearTimeout(timer); waiting.delete(apply); };
}
