/**
 * Octave — la LECTURE CONTINUE (vague 4M, M-17), pure : quand la file arrive à sa fin et que rien ne se répète,
 * des titres SUGGÉRÉS par le serveur s'y ajoutent, par paquets de `CONTINUOUS_BATCH`, puis un autre paquet à
 * l'approche de la fin de celui-ci — « la playlist ne se termine jamais » (Damien).
 *
 * La règle (décision du coordinateur, la même au bureau) :
 * - jamais quand la répétition est active (tout ou un titre) ni quand le réglage « Lecture continue » est coupé ;
 * - jamais un doublon : ni d'un titre de la file, ni d'un titre déjà suggéré dans la séance ;
 * - les entrées suggérées sont MARQUÉES (`QueueItem.suggested`) : la file les montre, la reprise les garde comme
 *   telles ; elles ne sont jamais écrites dans une playlist ni gardées hors ligne (rien ne les y met : ces gestes
 *   lisent les listes, jamais la file) ;
 * - elles vont au BOUT de la suite du contexte (dans `original`) : ni de la file d'attente de l'utilisateur, ni
 *   battues avec elle ; un nouveau contexte lancé les remplace, comme toute la suite.
 */

import type { MusicTrack } from "../music";
import { wrapTracks } from "./queueEntries";
import type { OctavePlayer } from "./octavePlayer";
import type { QueueItem, QueueState } from "./queueModel";

/** Combien de titres suggérés par paquet. */
export const CONTINUOUS_BATCH = 5;

/** Le paquet suivant se demande quand il ne reste plus que ce nombre de titres à venir (le courant non compris). */
export const CONTINUOUS_REFILL_AT = 1;

/** Pannes (ou paquets sans titre nouveau) d'affilée avant de renoncer jusqu'au prochain contexte. */
export const CONTINUOUS_MISSES_MAX = 3;

/**
 * Ce que la file demande au serveur — la forme de `MusicSuggestionsRequest` (contrat `music/musicSuggestions.ts`,
 * `POST /api/music/suggestions`), champ pour champ.
 */
export interface SuggestionAsk {
  /** Les titres qui donnent le ton : ceux de la file déjà joués (hors suggestions), les plus récents EN DERNIER. */
  seeds: string[];
  /** Les titres à ne pas proposer : toute la file et tout ce qui a déjà été suggéré dans la séance. */
  exclude: string[];
  count: number;
  /** La playlist d'où vient la file : le serveur écarte tous ses titres, même ceux que la file n'a pas. */
  playlistId?: string;
}

/** Au plus tant de graines et d'exclusions (bornes du contrat) : au-delà, les plus RÉCENTES. */
export const SUGGESTION_SEEDS_LIMIT = 50;
export const SUGGESTION_EXCLUDE_LIMIT = 2_000;

/** Faut-il un paquet de suggestions MAINTENANT ? */
export function continuousDue(q: QueueState, enabled: boolean): boolean {
  if (!enabled || q.repeat !== "off" || q.cursor < 0 || q.items.length === 0) return false;
  return q.items.length - 1 - q.cursor <= CONTINUOUS_REFILL_AT;
}

/** La demande au serveur pour cette file ; `proposed` : les clés déjà suggérées dans la séance, dans l'ordre. */
export function suggestionAsk(q: QueueState, proposed: Iterable<string>, count: number = CONTINUOUS_BATCH): SuggestionAsk {
  const played = q.items.slice(0, q.cursor + 1).filter((item) => !item.suggested);
  const source = played.length > 0 ? played : q.items.slice(0, q.cursor + 1);
  const seeds = lastUnique(source.map((item) => item.track.key), SUGGESTION_SEEDS_LIMIT);
  const exclude = lastUnique([...proposed, ...q.items.map((item) => item.track.key)], SUGGESTION_EXCLUDE_LIMIT);
  const playlist = /^playlist:(.+)$/.exec(q.contextId ?? "")?.[1];
  return { seeds, exclude, count, ...(playlist ? { playlistId: playlist } : {}) };
}

/** Sans doublon (la DERNIÈRE occurrence compte), dans l'ordre, au plus les `max` dernières. */
function lastUnique(keys: readonly string[], max: number): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (let i = keys.length - 1; i >= 0 && out.length < max; i -= 1) {
    const key = keys[i] as string;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(key);
  }
  return out.reverse();
}

/**
 * Ajoute les titres suggérés au bout de la file, marqués, sans doublon de la file ni de `proposed` ; rend la même
 * file si rien de nouveau. `proposed` n'est pas modifié (l'appelant y ajoute les clés rendues par `addedKeys`).
 */
export function appendSuggestions(q: QueueState, tracks: readonly MusicTrack[], proposed: ReadonlySet<string>): QueueState {
  if (q.cursor < 0) return q;
  const known = new Set([...q.items.map((item) => item.track.key), ...proposed]);
  const fresh = tracks.filter((track) => {
    if (known.has(track.key)) return false;
    known.add(track.key);
    return true;
  });
  if (fresh.length === 0) return q;
  // Un paquet = un LOT, numéroté à la suite des lots déjà dans la file (la rubrique d'une playlist en montre un).
  const batch = nextBatch(q);
  const added: QueueItem[] = wrapTracks(fresh).map((item) => ({ ...item, suggested: "continue" as const, batch }));
  return { ...q, items: [...q.items, ...added], original: [...q.original, ...added.map((item) => item.uid)] };
}

/** Le numéro du prochain lot de la lecture continue (1 pour une file qui n'en a aucun). */
export function nextBatch(q: QueueState): number {
  return q.items.reduce((max, item) => (item.suggested === "continue" ? Math.max(max, item.batch ?? 0) : max), 0) + 1;
}

/** Les entrées suggérées encore à venir (pour un « Retirer les suggestions », et les essais). */
export function upcomingSuggestions(q: QueueState): readonly QueueItem[] {
  return q.cursor < 0 ? [] : q.items.slice(q.cursor + 1).filter((item) => item.suggested === "continue");
}

/**
 * Retire les titres de la LECTURE CONTINUE (sauf celui qui joue) : la répétition vient d'être allumée (elle reboucle
 * sur la file de l'utilisateur, jamais sur des suggestions), ou la lecture continue vient d'être coupée. Les titres
 * d'une playlist ENRICHIE restent : ils font partie de la playlist affichée.
 */
export function dropSuggestions(q: QueueState): QueueState {
  const current = q.items[q.cursor];
  const gone = new Set(q.items.filter((item) => item.suggested === "continue" && item !== current).map((item) => item.uid));
  if (gone.size === 0) return q;
  const items = q.items.filter((item) => !gone.has(item.uid));
  return { ...q, items, original: q.original.filter((uid) => !gone.has(uid)), cursor: current ? items.indexOf(current) : q.cursor };
}

/**
 * Une playlist ENRICHIE lancée (M-18) : la file suit l'ordre affiché, et ses titres suggérés y sont marqués comme
 * ceux de la lecture continue (jamais des graines, jamais gardés). `keys` : les clés des titres suggérés.
 */
export function markSuggested(q: QueueState, keys: ReadonlySet<string>): QueueState {
  if (keys.size === 0) return q;
  let changed = false;
  const items = q.items.map((item) => {
    if (item.suggested || !keys.has(item.track.key)) return item;
    changed = true;
    return { ...item, suggested: "enrich" as const };
  });
  return changed ? { ...q, items } : q;
}

/** Après le lancement d'une playlist enrichie (rangée, « Lecture », « Aléatoire ») : ses suggestions marquées dans la file. */
export function markPlayerSuggested(player: OctavePlayer, contextId: string, keys: ReadonlySet<string>): void {
  const queue = player.snapshot.get().queue;
  if (keys.size === 0 || queue.contextId !== contextId) return;
  const marked = markSuggested(queue, keys);
  if (marked !== queue) player.snapshot.update({ queue: marked });
}
