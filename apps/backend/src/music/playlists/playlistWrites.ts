/**
 * Octave — les ÉCRITURES d'une playlist chez Jellyfin, une à la fois (vague 4L, priorité du lot : doublons au glisser).
 *
 * Relevé sur Jellyfin 10.11.11 (banc, playlists neuves de 1 500 entrées, par le serveur comme en direct) : un retrait
 * ou un ajout RÉPOND avant d'avoir réécrit la playlist, et l'écriture suivante, partie aussitôt, relit un état périmé
 * et l'écrase — des retraits perdus (1 500 → 1 022 au lieu de 750), puis des ajouts qui écrivent des DOUBLONS
 * (1 500 → 1 589 à 2 033) et un ordre faux. 60 titres : trop court pour se voir. Chaque écriture attend donc que
 * Jellyfin la montre (son total, `playlistSettle.ts`) avant la suivante ; une réécriture se relit à la fin et se
 * reprend (deux fois au plus) si l'ordre voulu n'y est pas.
 */

import { jfWrite, q } from "../jellyfin/musicJellyfin";
import { playlistEntries, playlistEntryCount } from "./playlistJellyfin";
import { chunks, planRewrite, type PlaylistEntryRef } from "./playlistOrder";
import { waitForCount } from "./playlistSettle";

/** 100 identifiants (~3,3 Kio) par requête : sous la borne de 8 Kio de la ligne de requête de Jellyfin. */
const BATCH = 100;
/** Une réécriture que Jellyfin n'a pas suivie se reprend, deux fois au plus. */
const REWRITE_ROUNDS = 3;

export type WriteFailure = "not_found" | "forbidden" | "unavailable";

/** Attend que Jellyfin montre `expected` entrées ; pas vu à temps : le journal le dit, l'écriture continue. */
async function settle(userId: string, playlistId: string, expected: number): Promise<void> {
  if ((await waitForCount(() => playlistEntryCount(userId, playlistId), expected)) === "late") {
    console.warn(`[music] une écriture de playlist pas vue à temps chez Jellyfin (${expected} entrées attendues) : la suite continue`);
  }
}

/**
 * L'ajout à la FIN, au nom du compte, par lots dans l'ordre : Jellyfin y juge ses droits (404/403). `known` : le nombre
 * d'entrées avant, quand chaque élément ajouté est ABSENT (une réécriture, des titres neufs) — chaque lot attend alors
 * d'être vu avant le suivant.
 */
export async function append(userId: string, playlistId: string, itemIds: string[], known?: number): Promise<WriteFailure | null> {
  let count = known;
  for (const batch of chunks(itemIds, BATCH)) {
    const path = `/Playlists/${q(playlistId)}/Items?ids=${batch.map(q).join(",")}&userId=${q(userId)}`;
    let added = await jfWrite(path, "POST");
    // Un lot refusé par une panne passagère se retente une fois : la fin retirée ne se perd pas en silence.
    if (!added.ok && added.status !== 404 && added.status !== 403 && added.status !== 401) added = await jfWrite(path, "POST");
    if (!added.ok) return added.status === 404 ? "not_found" : added.status === 403 || added.status === 401 ? "forbidden" : "unavailable";
    if (count !== undefined) {
      count += batch.length;
      await settle(userId, playlistId, count);
    }
  }
  return null;
}

const sameOrder = (entries: readonly PlaylistEntryRef[], desired: readonly string[]) =>
  entries.length === desired.length && entries.every((entry, at) => entry.itemId === desired[at]);

/**
 * Mène la playlist de `current` à `desired` : retire la fin à partir du premier rang qui diffère, puis la rajoute dans
 * l'ordre voulu, chaque écriture vue par Jellyfin avant la suivante ; relue à la fin, reprise si besoin. Un retrait qui
 * échoue en route remet ce qui était déjà parti (rien ne se perd).
 */
export async function rewriteTo(userId: string, playlistId: string, current: PlaylistEntryRef[], desired: string[]): Promise<boolean> {
  let now = current;
  for (let round = 0; round < REWRITE_ROUNDS; round += 1) {
    const plan = planRewrite(now, desired);
    if (!plan) return true;
    let count = now.length;
    // Sans contrôle de propriétaire chez Jellyfin : l'appelant a vérifié le droit (`authorize`).
    for (const batch of chunks(plan.remove, BATCH)) {
      const removed = await jfWrite(`/Playlists/${q(playlistId)}/Items?entryIds=${batch.map(q).join(",")}`, "DELETE");
      if (!removed.ok) {
        // Ce qui est déjà retiré revient à la fin, dans l'ordre voulu : rien ne se perd.
        const gone = new Set(plan.remove.slice(0, plan.remove.indexOf(batch[0]!)));
        const goneItems = new Set(now.filter((e) => gone.has(e.entryId)).map((e) => e.itemId));
        const back = plan.append.filter((id) => goneItems.has(id));
        if (back.length > 0) await append(userId, playlistId, back);
        return false;
      }
      count -= batch.length;
      await settle(userId, playlistId, count);
    }
    if ((await append(userId, playlistId, plan.append, count)) !== null) return false;
    const after = await playlistEntries(userId, playlistId);
    if (!after) return false;
    if (sameOrder(after, desired)) return true;
    console.warn(`[music] l'ordre d'une playlist n'a pas tenu chez Jellyfin (${after.length} entrées pour ${desired.length}) : reprise`);
    now = after;
  }
  return false;
}
