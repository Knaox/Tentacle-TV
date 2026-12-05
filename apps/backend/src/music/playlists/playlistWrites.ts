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
import { chunks, keepingAll, planRewrite, type PlaylistEntryRef, type TailRewrite } from "./playlistOrder";
import { waitForCount } from "./playlistSettle";

/** 100 identifiants (~3,3 Kio) par requête : sous la borne de 8 Kio de la ligne de requête de Jellyfin. */
const BATCH = 100;
/** Une réécriture que Jellyfin n'a pas suivie se reprend, deux fois au plus. */
const REWRITE_ROUNDS = 3;

export type WriteFailure = "not_found" | "forbidden" | "unavailable";

/**
 * Attend que Jellyfin montre `expected` entrées ; pas vu à temps : le journal le dit, l'écriture continue. Rend le total
 * sur lequel compter ensuite : celui VU quand il n'est pas tombé juste — un autre client a écrit pendant ce temps, et
 * chaque lot suivant attendait 10 s pour rien (vague 4M, banc : 90 à 141 s pour un seul ajout à une playlist de 300).
 */
async function settle(userId: string, playlistId: string, expected: number): Promise<number> {
  let seen: number | null = null;
  const read = async () => (seen = await playlistEntryCount(userId, playlistId));
  if ((await waitForCount(read, expected)) !== "late") return expected;
  console.warn(`[music] une écriture de playlist pas vue à temps chez Jellyfin (${expected} entrées attendues) : la suite continue`);
  return seen ?? expected;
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
    if (count !== undefined) count = await settle(userId, playlistId, count + batch.length);
  }
  return null;
}

const sameOrder = (entries: readonly PlaylistEntryRef[], desired: readonly string[]) =>
  entries.length === desired.length && entries.every((entry, at) => entry.itemId === desired[at]);

/** Un tour d'écriture : la fin retirée par lots, puis remise dans l'ordre voulu ; `false` si un lot est refusé en route. */
async function writePlan(userId: string, playlistId: string, now: readonly PlaylistEntryRef[], plan: TailRewrite): Promise<boolean> {
  let count = now.length;
  // Sans contrôle de propriétaire chez Jellyfin : l'appelant a vérifié le droit (`authorize`).
  for (const batch of chunks(plan.remove, BATCH)) {
    const removed = await jfWrite(`/Playlists/${q(playlistId)}/Items?entryIds=${batch.map(q).join(",")}`, "DELETE");
    if (!removed.ok) return false;
    count = await settle(userId, playlistId, count - batch.length);
  }
  return (await append(userId, playlistId, plan.append, count)) === null;
}

/**
 * Les pauses avant chaque essai de remise (la première aussitôt) : Jellyfin lent ou en panne passagère. Une minute en
 * tout — le verrou de la playlist reste pris, mieux vaut un geste lent qu'une fin perdue (banc : Jellyfin figé 45 s en
 * pleine réécriture, 300 → 101 titres avant ce correctif).
 */
export const PUT_BACK_PAUSES_MS = [0, 1_000, 3_000, 10_000, 30_000];
const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/**
 * Vague 4M, M-19 : un lot refusé EN ROUTE laissait la fin déjà retirée hors de la playlist — perdue (une seule nouvelle
 * tentative par lot, puis `false`). Ce qui manque à `wanted`, relu chez Jellyfin, revient à la fin dans l'ordre voulu,
 * jusqu'à cinq essais ; jamais rien n'est retiré ici. `false` : la playlist a encore des absents (le journal le dit).
 */
async function putBack(userId: string, playlistId: string, wanted: readonly string[]): Promise<boolean> {
  for (const ms of PUT_BACK_PAUSES_MS) {
    if (ms > 0) await pause(ms);
    const there = await playlistEntries(userId, playlistId);
    if (!there) continue;
    const present = new Set(there.map((e) => e.itemId));
    const missing = [...new Set(wanted.filter((id) => !present.has(id)))];
    if (missing.length === 0 || (await append(userId, playlistId, missing, there.length)) === null) return true;
  }
  console.error(`[music] une réécriture de playlist n'a pas pu remettre tous ses titres (${playlistId}) : Jellyfin les refuse`);
  return false;
}

/**
 * Mène la playlist de `current` à `desired` : retire la fin à partir du premier rang qui diffère, puis la rajoute dans
 * l'ordre voulu, chaque écriture vue par Jellyfin avant la suivante ; relue à la fin, reprise si besoin.
 * Une réécriture ne retire JAMAIS un titre (M-19) : un élément de la playlist que l'ordre voulu ignore — posé pendant
 * l'écriture par un autre client de Jellyfin, ou le bureau en direct — est gardé (`keepingAll`), et un lot refusé en
 * route remet ce qui était déjà parti (`putBack`).
 */
export async function rewriteTo(userId: string, playlistId: string, current: PlaylistEntryRef[], desired: string[]): Promise<boolean> {
  let now = current;
  let wanted = keepingAll(current, desired);
  for (let round = 0; round < REWRITE_ROUNDS; round += 1) {
    const plan = planRewrite(now, wanted);
    if (!plan) return true;
    if (!(await writePlan(userId, playlistId, now, plan)) && !(await putBack(userId, playlistId, wanted))) return false;
    const after = await playlistEntries(userId, playlistId);
    if (!after) return false;
    if (sameOrder(after, wanted)) return true;
    console.warn(`[music] l'ordre d'une playlist n'a pas tenu chez Jellyfin (${after.length} entrées pour ${wanted.length}) : reprise`);
    wanted = keepingAll(after, wanted);
    now = after;
  }
  return false;
}
