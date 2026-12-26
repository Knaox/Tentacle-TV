/**
 * Le lien d'un QR code remis par le système, en attente de l'écran qui le lira. En MÉMOIRE seulement : il porte de quoi
 * connecter un appareil, il ne passe donc ni dans une route, ni dans un journal, ni dans le stockage. Il se prend une
 * fois. Module PUR.
 */
let waiting: string | null = null;
/** Le dernier lien qui a OUVERT l'app : expo-router peut le relire, il ne se rejoue pas. */
let opened: string | null = null;
const listeners = new Set<() => void>();

/** `initial` : l'app a été ouverte par ce lien. */
export function keepLink(link: string, initial: boolean): void {
  if (initial && link === opened) return;
  if (initial) opened = link;
  waiting = link;
  for (const listener of [...listeners]) listener();
}

/** Un lien attend-il ? */
export function linkWaits(): boolean {
  return waiting !== null;
}

/** Le lien qui attend, s'il y en a un : il n'attend plus. */
export function takeLink(): string | null {
  const link = waiting;
  waiting = null;
  return link;
}

export function subscribeLink(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
