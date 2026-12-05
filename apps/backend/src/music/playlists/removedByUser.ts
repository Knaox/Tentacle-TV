/**
 * Octave — un titre que l'UTILISATEUR vient de retirer d'une playlist n'y revient pas sans geste (vague 4M, M-19).
 *
 * Journaux du serveur de Damien (05/12, 00:23 UTC) : il retire de sa playlist « Jane! » — le fichier que Lidarr avait
 * livré pour ce titre, l'audio d'un autre (L-16) —, écoute la version de YouTube Music et l'ajoute par l'extension ; 16 s
 * plus tard, l'extension la reconnaît dans la bibliothèque (« Jellyfin fait foi ») et REMET l'élément retiré : le titre
 * ajouté disparaît, le titre retiré revient. Aucune extension ne remet donc dans une playlist un élément que
 * l'utilisateur en a retiré depuis moins de 24 h : l'insertion le laisse dehors et le DIT (`jellyfin.playlistInsert`
 * → `skipped: "removedByUser"`), l'extension garde alors le titre demandé tel quel.
 *
 * Gardé en mémoire (un redémarrage l'oublie : la fenêtre qui compte est celle du geste) ; un AJOUT par le cœur — un geste
 * de l'utilisateur — l'efface.
 */

import { normalizeId } from "../jellyfin/musicJellyfin";

export const REMOVED_HOLD_MS = 24 * 3_600_000;
const removed = new Map<string, Map<string, number>>();

function prune(now: number): void {
  for (const [playlist, items] of removed) {
    for (const [item, at] of items) if (now - at >= REMOVED_HOLD_MS) items.delete(item);
    if (items.size === 0) removed.delete(playlist);
  }
}

/** L'utilisateur a retiré cet élément de cette playlist (le retrait d'une entrée, `removeFromPlaylist`). */
export function noteRemovedByUser(playlistId: string, itemId: string, now = Date.now()): void {
  prune(now);
  const key = normalizeId(playlistId);
  const items = removed.get(key) ?? new Map<string, number>();
  items.set(normalizeId(itemId), now);
  removed.set(key, items);
}

/** L'utilisateur les remet lui-même (un ajout par le cœur) : plus rien ne les retient. */
export function forgetRemovedByUser(playlistId: string, itemIds: readonly string[]): void {
  const items = removed.get(normalizeId(playlistId));
  if (!items) return;
  for (const id of itemIds) items.delete(normalizeId(id));
}

/** Ceux de ces éléments que l'utilisateur a retirés de cette playlist depuis moins de 24 h. */
export function heldOut(playlistId: string, itemIds: readonly string[], now = Date.now()): string[] {
  const items = removed.get(normalizeId(playlistId));
  if (!items) return [];
  return itemIds.filter((id) => {
    const at = items.get(normalizeId(id));
    return at !== undefined && now - at < REMOVED_HOLD_MS;
  });
}

export function resetRemovedByUserForTests(): void {
  removed.clear();
}
