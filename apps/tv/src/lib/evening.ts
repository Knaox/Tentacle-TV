import { eveningAfter, eveningBefore, type EveningTitle } from "@tentacle-tv/tv-core";

/**
 * LA SOIRÉE en cours (« Lancer la soirée », Ma liste ; règle : tv-core
 * `library/evening`). Ma liste la pose, le lecteur la suit : le titre d'après y
 * prend la place de l'épisode suivant. Dans la mémoire de l'app, au compte qui
 * l'a posée : rien n'est gardé d'un lancement à l'autre.
 */
let running: { userId: string; titles: readonly EveningTitle[] } | null = null;

export interface EveningAround {
  previous: EveningTitle | null;
  next: EveningTitle | null;
}

const NOTHING: EveningAround = { previous: null, next: null };

/** Pose la soirée ; elle remplace la précédente. */
export function startEvening(userId: string, titles: readonly EveningTitle[]): void {
  running = { userId, titles };
}

/** Ce qui entoure ce titre dans la soirée du compte ; rien s'il n'en est pas. */
export function eveningAround(userId: string | null | undefined, itemId: string | undefined): EveningAround {
  if (!running || !itemId || running.userId !== userId) return NOTHING;
  return { previous: eveningBefore(running.titles, itemId), next: eveningAfter(running.titles, itemId) };
}
