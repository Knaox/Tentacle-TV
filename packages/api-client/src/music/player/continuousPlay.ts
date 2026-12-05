/**
 * Octave — la LECTURE CONTINUE branchée sur le lecteur (vague 4M, M-17) : la règle est pure
 * (`@tentacle-tv/shared/octave` › `queueSuggestions.ts`) ; ce module la suit sur la file, demande un paquet de
 * suggestions au serveur quand elle approche de sa fin, et l'ajoute. Le même pour le web et le mobile.
 *
 * - Demandée quand le titre SONNE (jamais pendant son ouverture), une en vol à la fois ; une panne, ou un paquet sans titre nouveau, attend le titre suivant pour
 *   réessayer, et `CONTINUOUS_MISSES_MAX` de suite arrêtent jusqu'au contexte suivant — jamais une boucle.
 * - Sans réseau, la demande échoue : rien ne s'ajoute, la lecture s'arrête au bout de la file comme avant.
 * - La file finie AVANT la réponse (réseau lent) : le premier titre suggéré démarre à l'arrivée.
 * - Répétition allumée ou réglage coupé : les suggestions déjà dans la file s'en vont (sauf celle qui joue).
 */

import type { MusicTrack } from "@tentacle-tv/shared/music";
import {
  advance,
  appendSuggestions,
  CONTINUOUS_MISSES_MAX,
  continuousDue,
  currentItem,
  dropSuggestions,
  suggestionAsk,
  type OctavePlayer,
  type QueueState,
  type SuggestionAsk,
} from "@tentacle-tv/shared/octave";

/** La requête au serveur (`fetchMusicSuggestions`) : `null` en cas d'échec (réseau, serveur), une liste (vide comprise) sinon. */
export type SuggestionFetch = (ask: SuggestionAsk) => Promise<readonly MusicTrack[] | null>;

export interface ContinuousPlayDeps {
  /** Le réglage « Lecture continue » ET la capacité du serveur ET le réseau : tout doit dire oui. */
  enabled: () => boolean;
  /** Prévient quand `enabled` peut avoir changé (réglage touché, capacité connue, réseau revenu). */
  subscribeEnabled?: (listener: () => void) => () => void;
  fetch: SuggestionFetch;
}

/** Au plus tant de clés retenues pour « déjà suggéré dans la séance ». */
const PROPOSED_MAX = 1_000;

/** L'empreinte d'un contexte : un nouveau contexte lancé remet les échecs à zéro. */
const contextOf = (q: QueueState): string => `${q.contextId ?? ""}|${q.original[0] ?? ""}`;

export function followQueueWithSuggestions(player: OctavePlayer, deps: ContinuousPlayDeps): () => void {
  const proposed = new Set<string>();
  let inFlight = false;
  let misses = 0;
  let waitUid: string | null = null;
  let context = "";
  let wasEnabled = false;

  const remember = (keys: readonly string[]) => {
    for (const key of keys) proposed.add(key);
    while (proposed.size > PROPOSED_MAX) proposed.delete(proposed.values().next().value as string);
  };

  const check = (): void => {
    const snap = player.snapshot.get();
    const queue = snap.queue;
    const enabled = deps.enabled();
    // Rallumée (réglage, réseau revenu, capacité connue) : les pannes d'avant ne comptent plus (contrat, règle 5).
    if (enabled && !wasEnabled) {
      misses = 0;
      waitUid = null;
    }
    wasEnabled = enabled;
    if (!enabled || queue.repeat !== "off") {
      const dropped = dropSuggestions(queue);
      if (dropped !== queue) {
        player.snapshot.update({ queue: dropped });
        player.scheduleNext();
      }
      return;
    }
    const ctx = contextOf(queue);
    if (ctx !== context) {
      context = ctx;
      misses = 0;
      waitUid = null;
    }
    // Seulement une fois le titre SONNANT (jamais pendant son ouverture, que rien ne lui dispute), ou la file finie ;
    // rien pour une session reprise en pause ni une file vidée.
    if (!snap.current || (snap.phase !== "playing" && snap.phase !== "ended")) return;
    if (inFlight || misses >= CONTINUOUS_MISSES_MAX || !continuousDue(queue, enabled)) return;
    const uid = currentItem(queue)?.uid ?? null;
    if (uid !== null && uid === waitUid) return;
    inFlight = true;
    const ask = suggestionAsk(queue, proposed);
    void deps
      .fetch(ask)
      .catch(() => null)
      .then((tracks) => {
        inFlight = false;
        const now = player.snapshot.get();
        // Le monde a bougé pendant la requête (autre contexte, répétition, réglage) : la réponse ne vaut plus.
        if (contextOf(now.queue) !== ctx || !continuousDue(now.queue, deps.enabled())) return;
        const next = tracks ? appendSuggestions(now.queue, tracks, proposed) : now.queue;
        if (next === now.queue) {
          misses += 1;
          waitUid = currentItem(now.queue)?.uid ?? null;
          return;
        }
        misses = 0;
        waitUid = null;
        remember(next.items.slice(now.queue.items.length).map((item) => item.track.key));
        player.snapshot.update({ queue: next });
        if (now.phase === "ended") {
          const moved = advance(next, true);
          if (moved) player.startItem(moved, 0, "chained");
        } else player.scheduleNext();
      });
  };

  const offSnapshot = player.snapshot.subscribe(check);
  const offEnabled = deps.subscribeEnabled?.(check) ?? (() => undefined);
  check();
  return () => {
    offSnapshot();
    offEnabled();
  };
}

/**
 * La PORTE de la lecture continue pour un client : le réglage, la capacité `music.suggestions` et le réseau, posés par
 * l'application (`set`, depuis ses crochets), lus et suivis par `followQueueWithSuggestions`.
 */
export interface ContinuousGate {
  enabled: () => boolean;
  subscribe: (listener: () => void) => () => void;
  set: (on: boolean) => void;
}

export function createContinuousGate(): ContinuousGate {
  let on = false;
  const listeners = new Set<() => void>();
  return {
    enabled: () => on,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    set: (next) => {
      if (next === on) return;
      on = next;
      for (const listener of [...listeners]) listener();
    },
  };
}
