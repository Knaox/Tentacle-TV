/**
 * Octave — la rubrique « Suggestions pour la suite » d'une PLAYLIST (lot S1205, demande de Damien du 05/12), pure.
 * Le même comportement au bureau et sur le mobile ; l'écran ne fait qu'afficher ce que cette règle décide.
 *
 * - La rubrique vit SOUS la playlist, à part : ses titres ne sont pas dans la playlist (compte, durée, tri, filtre,
 *   « Modifier », garde hors ligne n'en savent rien). Conditions : celles de la lecture continue (réglage, capacité
 *   `music.suggestions`, en ligne — la porte de l'app) et la répétition coupée. Sinon : pas de rubrique.
 * - UNE SEULE VÉRITÉ : si la file vient de cette playlist et porte des titres de la lecture continue, la rubrique montre
 *   le LOT où se trouve la lecture (le 1er tant qu'on est dans la playlist) — jamais une liste qui s'allonge ; la file,
 *   elle, garde tout. Sinon la page montre SES suggestions (une demande, quand la rubrique va être vue), et ce sont
 *   elles qui partent dans la file quand on lance la lecture depuis cette page (`adoptPageSuggestions`).
 * - Toucher un titre de la rubrique le joue, et la suite continue (`startAtSuggestion`).
 * - « Enrichir » (M-18) n'est pas touché : ses titres restent intercalés dans la playlist, marqués `enrich`.
 */

import type { MusicTrack } from "../music";
import type { OctavePlayer } from "./octavePlayer";
import type { QueueItem, QueueState } from "./queueModel";
import { jumpTo } from "./queueFiles";
import { appendSuggestions, CONTINUOUS_BATCH, SUGGESTION_EXCLUDE_LIMIT, SUGGESTION_SEEDS_LIMIT, type SuggestionAsk } from "./queueSuggestions";

/** Ce que la rubrique montre. */
export type PlaylistRubric =
  /** Le lot de la file où se trouve la lecture ; `currentUid` : l'entrée qui joue, si elle est de ce lot. */
  | { kind: "queue"; items: readonly QueueItem[]; currentUid: string | null }
  /** Les suggestions demandées par la page (la file ne vient pas de cette playlist, ou n'en porte pas encore). */
  | { kind: "page"; tracks: readonly MusicTrack[] }
  /** Rien n'est encore arrivé : la place de la rubrique, en attente. */
  | { kind: "loading" };

export interface PlaylistRubricInput {
  queue: QueueState;
  /** `playlist:<id>` : le contexte de la page. */
  contextId: string;
  /** La porte de la lecture continue (réglage, capacité, en ligne). */
  enabled: boolean;
  /** Les suggestions de la page : `undefined` en attente, `null` en panne, une liste sinon. */
  pageTracks: readonly MusicTrack[] | null | undefined;
}

/** Les lots de la lecture continue dans la file, dans l'ordre de lecture. */
export function continueLots(q: QueueState): QueueItem[][] {
  const lots = new Map<number, QueueItem[]>();
  for (const item of q.items) {
    if (item.suggested !== "continue") continue;
    const batch = item.batch ?? 1;
    const lot = lots.get(batch);
    if (lot) lot.push(item);
    else lots.set(batch, [item]);
  }
  return [...lots.values()];
}

/** Le lot à montrer : celui de l'entrée qui joue ; sinon le premier encore à venir ; sinon le dernier. */
export function currentLot(q: QueueState): QueueItem[] | null {
  const lots = continueLots(q);
  if (lots.length === 0) return null;
  const current = q.items[q.cursor];
  const playing = current ? lots.find((lot) => lot.includes(current)) : undefined;
  if (playing) return playing;
  const ahead = new Set(q.cursor < 0 ? [] : q.items.slice(q.cursor + 1));
  return lots.find((lot) => lot.some((item) => ahead.has(item))) ?? (lots[lots.length - 1] as QueueItem[]);
}

/** Les rubriques permises : la porte ouverte et la répétition coupée. */
export function rubricAllowed(q: QueueState, enabled: boolean): boolean {
  return enabled && q.repeat === "off";
}

/** Ce que la rubrique d'une playlist montre ; `null` : pas de rubrique (et rien d'autre ne change). */
export function playlistRubric({ queue, contextId, enabled, pageTracks }: PlaylistRubricInput): PlaylistRubric | null {
  if (!rubricAllowed(queue, enabled)) return null;
  if (queue.contextId === contextId) {
    const lot = currentLot(queue);
    if (lot) {
      const current = queue.items[queue.cursor];
      return { kind: "queue", items: lot, currentUid: current && lot.includes(current) ? current.uid : null };
    }
  }
  if (pageTracks === undefined) return { kind: "loading" };
  return pageTracks && pageTracks.length > 0 ? { kind: "page", tracks: pageTracks.slice(0, CONTINUOUS_BATCH) } : null;
}

/** La file doit-elle les demander elle-même ? Non quand elle vient de cette playlist et en porte déjà. */
export function pageNeedsOwnSuggestions(q: QueueState, contextId: string): boolean {
  return q.contextId !== contextId || continueLots(q).length === 0;
}

/**
 * La demande de la PAGE (`POST /api/music/suggestions`, tel quel) : le ton est donné par la playlist (ses derniers
 * titres EN DERNIER, comme les graines de la file), aucun de ses titres n'est proposé, et le serveur écarte les autres.
 */
export function pageSuggestionAsk(playlistId: string, tracks: readonly MusicTrack[]): SuggestionAsk {
  const keys = uniqueKeys(tracks.map((track) => track.key));
  return {
    seeds: keys.slice(-SUGGESTION_SEEDS_LIMIT),
    exclude: keys.slice(-SUGGESTION_EXCLUDE_LIMIT),
    count: CONTINUOUS_BATCH,
    playlistId,
  };
}

function uniqueKeys(keys: readonly string[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (let i = keys.length - 1; i >= 0; i -= 1) {
    const key = keys[i] as string;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(key);
  }
  return out.reverse();
}

/**
 * Les suggestions de la page entrent dans la file (un lot, au bout, marqué) : la file vient de cette playlist, la
 * lecture continue est permise et la file n'en porte encore aucune. Sinon, la même file (rien ne change).
 */
export function adoptPageSuggestions(q: QueueState, contextId: string, tracks: readonly MusicTrack[] | null | undefined, enabled: boolean): QueueState {
  if (!tracks || tracks.length === 0 || q.contextId !== contextId || !rubricAllowed(q, enabled)) return q;
  if (continueLots(q).length > 0) return q;
  return appendSuggestions(q, tracks.slice(0, CONTINUOUS_BATCH), new Set());
}

/** Les suggestions de la page arrivent pendant que la file de cette playlist joue sans en porter : elles y entrent. */
export function adoptIntoPlayer(player: OctavePlayer, contextId: string, tracks: readonly MusicTrack[] | null | undefined, enabled: boolean): void {
  const queue = player.snapshot.get().queue;
  const next = adoptPageSuggestions(queue, contextId, tracks, enabled);
  if (next === queue) return;
  player.snapshot.update({ queue: next });
  player.scheduleNext();
}

/**
 * Toucher un titre de la rubrique quand la file ne le porte pas encore : la playlist lancée (`q`, toute neuve), les
 * suggestions de la page au bout, et la lecture saute à ce titre — la suite continue avec les suivants du lot.
 */
export function startAtSuggestion(q: QueueState, contextId: string, tracks: readonly MusicTrack[], key: string, enabled: boolean): QueueState {
  const adopted = adoptPageSuggestions(q, contextId, tracks, enabled);
  const target = adopted.items.find((item) => item.suggested === "continue" && item.track.key === key);
  return target ? jumpTo(adopted, target.uid) : adopted;
}

/** L'entrée de la file qui porte ce titre suggéré (pour y sauter quand la file vient de la playlist). */
export function queuedSuggestion(q: QueueState, contextId: string, key: string): QueueItem | null {
  if (q.contextId !== contextId) return null;
  return q.items.find((item) => item.suggested === "continue" && item.track.key === key) ?? null;
}

/** La suite du contexte de la file, séparée : les titres du contexte, puis ceux de la lecture continue. */
export function splitContextSuggestions(contextQueue: readonly QueueItem[]): { context: QueueItem[]; suggestions: QueueItem[] } {
  return {
    context: contextQueue.filter((item) => item.suggested !== "continue"),
    suggestions: contextQueue.filter((item) => item.suggested === "continue"),
  };
}
