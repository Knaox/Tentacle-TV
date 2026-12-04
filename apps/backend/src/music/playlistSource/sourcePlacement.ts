/**
 * Octave — une insertion de l'API d'hôte (`jellyfin.playlistInsert`, l'extension qui fait venir les absents) dans
 * une playlist IMPORTÉE : à SA place dans l'ordre de la source, lue dans la playlist TELLE QU'ELLE EST, sous son
 * verrou (`insertAt`). La position que l'extension envoie a été calculée à l'import et chaque insertion la rendait
 * fausse (27/10, une playlist importée d'Apple Music : 59 inversions, présents rejetés à la fin à l'envers) :
 * elle n'est plus qu'un repli — playlist sans relevé (importée avant la 1.40.0, pas encore réparée), titre que
 * rien ne relie à la source.
 *
 * L'élément posé est lié à son titre dans le relevé : il sert de repère aux suivants et date « Date d'ajout ».
 * Toute insertion de l'extension est datée par sa place (`listOrder/arrivalPlan.ts`), jamais « maintenant ».
 *
 * Un AJOUT DE L'UTILISATEUR qui arrive (l'extension le dit : `addedAt`, sans rang de la source — Sillon, hôte
 * 1.41.0) garde la place DEMANDÉE — en tête depuis `music.addOnTop` —, jamais celle d'un titre de la source :
 * le « monde clos » des arrivées d'un import (`sourceLooseMatch.ts`) le rapprochait d'un titre encore manquant
 * et le posait au milieu de la playlist (vague 4K, K-7 : « elle ne se met jamais tout en haut »). Il est lié au
 * relevé comme avant (une arrivée de l'import ne le doublera pas).
 */

import { sourcePlace } from "../contract/musicSourceOrder";
import { rowsByIds } from "../index/indexQueries";
import { normalizeId } from "../jellyfin/musicJellyfin";
import { noteArrival, topPlaceAt } from "../listOrder/addedDates";
import { insertAt, underPlaylistLock, type PlaylistResult } from "../playlists/playlistService";
import { readNewTracks } from "../playlists/playlistSettingsStore";
import { rankForInsert } from "./sourceBinding";
import { bound, ranksByItem, removedAt } from "./sourceRecord";
import { readPlaylistSource, savePlaylistSource } from "./sourceStore";

/**
 * Insère pour l'extension ; `sourceIndex` : le rang du titre dans la source de l'import ; `addedAt` : quand l'ajout a
 * été demandé (l'attente qui arrive). Rend la place prise.
 */
export function insertFromHost(userId: string, playlistId: string, itemIds: string[], position: number, sourceIndex?: number, addedAt?: number): Promise<PlaylistResult<number>> {
  const ids = itemIds.map(normalizeId);
  const userAdd = addedAt !== undefined && sourceIndex === undefined;
  let keep: (() => Promise<void>) | null = null;
  return insertAt(
    userId,
    playlistId,
    ids,
    async (before) => {
      // Un ajout de l'utilisateur qui arrive, demandé en tête OU à la fin (« un ajout », depuis Octave comme depuis
      // l'interface de l'extension) : là où la playlist fait entrer ses nouveaux titres (`newTracksPlace.ts`) — en
      // tête, sous les titres ajoutés en tête depuis sa demande (L-8) ; en bas, à la fin. Une place au milieu se garde.
      const asked = async (): Promise<number> => {
        if (!userAdd || (position !== 0 && position < before.length)) return position;
        if ((await readNewTracks(playlistId)) === "bottom") return before.length;
        return topPlaceAt(playlistId, before.map((e) => e.itemId), addedAt!).catch(() => position);
      };
      const record = await readPlaylistSource(playlistId).catch(() => null);
      if (!record || ids.length === 0) return asked();
      const row = (await rowsByIds(ids.slice(0, 1)).catch(() => new Map())).get(ids[0]!) ?? null;
      const found = rankForInsert(record, row, sourceIndex);
      if (!found) return asked();
      keep = () => savePlaylistSource(bound(record, found.rank, ids));
      if (!found.place || userAdd) return asked();
      const ranks = ranksByItem(record);
      return sourcePlace(before.map((e) => ranks.get(e.itemId) ?? null), found.rank) ?? position;
    },
    async (at, before) => {
      await keep?.().catch((error: unknown) => console.warn("[music] liaison à l'ordre de la source non gardée :", (error as Error).message));
      // Une arrivée ou un fichier remplacé : daté par sa place, jamais « maintenant » (`listOrder/arrivalPlan.ts`).
      await noteArrival(playlistId, before.map((e) => e.itemId), ids, at, addedAt);
    },
  );
}

/**
 * L'utilisateur a retiré de la playlist l'entrée qui tenait le titre de rang `rank` (une extension le dit,
 * `jellyfin.playlistSourceRemoved`) : le relevé le garde RETIRÉ, son arrivée ne l'y remet jamais. Sous le verrou de la
 * playlist (une insertion relit et réécrit le même relevé). Rend `false` sans relevé ou sans titre de ce rang.
 */
export function markSourceRemoved(playlistId: string, rank: number): Promise<boolean> {
  return underPlaylistLock(playlistId, async () => {
    const record = await readPlaylistSource(playlistId);
    const next = record ? removedAt(record, rank) : null;
    if (!next) return false;
    await savePlaylistSource(next);
    return true;
  });
}
