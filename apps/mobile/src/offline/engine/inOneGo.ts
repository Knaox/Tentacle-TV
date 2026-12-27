/**
 * UNE relecture pour vingt nouvelles. Le moteur annonce chaque titre qui part, qui finit, qui se range : la première
 * nouvelle se montre tout de suite, celles qui suivent de près se lisent ensemble, une fois, après un court repos.
 *
 * App derrière, aucun repos : personne ne regarde, mais la notification « Prêt » et le suivi du système en dépendent, et une
 * attente pourrait s'endormir avec l'app. Module PUR.
 */
export const NEWS_REST_MS = 500;

export function inOneGo(read: () => Promise<void>, inFront: () => boolean): () => void {
  /** Une relecture court, ou se repose. */
  let busy = false;
  let more = false;
  const next = (): void => {
    busy = false;
    if (more) go();
  };
  const go = (): void => {
    busy = true;
    more = false;
    void read().catch(() => undefined).then(() => (inFront() ? setTimeout(next, NEWS_REST_MS) : next()));
  };
  return () => {
    if (busy) more = true;
    else go();
  };
}
