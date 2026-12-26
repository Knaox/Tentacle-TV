/** Un appareil vient d'être validé : il n'est dans la liste qu'une fois SA session retirée, à son prochain relevé. */
const REGISTERED_AFTER_MS = 3_500;
const listeners = new Set<() => void>();

export function noteConnected(): void {
  setTimeout(() => { for (const listener of [...listeners]) listener(); }, REGISTERED_AFTER_MS);
}

export function onConnected(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
