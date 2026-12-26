/**
 * Le Jellyfin choisi à l'entrée, le temps de s'y connecter EN DIRECT. En mémoire seulement : rien n'est gardé
 * avant une session ouverte — le moteur, lui, se souvient des serveurs qu'il a trouvés (`connect/discover`) et
 * sait, au lancement suivant, à la connexion duquel ramener (`connect/entry`).
 *
 * Module PUR : testé sous vitest.
 */
export interface JellyfinTarget {
  baseUrl: string;
  name: string | null;
  version: string | null;
}

let target: JellyfinTarget | null = null;
const listeners = new Set<() => void>();

export function getJellyfinTarget(): JellyfinTarget | null {
  return target;
}

export function setJellyfinTarget(next: JellyfinTarget | null): void {
  if (target?.baseUrl === next?.baseUrl && target?.name === next?.name) return;
  target = next;
  for (const listener of [...listeners]) listener();
}

export function subscribeJellyfinTarget(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
