import { useEffect } from "react";
import { spokenQuery } from "@tentacle-tv/tv-core";
import { useStableHandler } from "../hooks/useStableHandler";

/**
 * La demande faite à la voix hors du champ de saisie, en attente de l'écran de
 * recherche — une seule, la dernière. Une PHRASE (Apple TV : la dictée du
 * système la remet toute faite), ou l'ordre d'ÉCOUTER (Android TV : la touche
 * de recherche de la télécommande ; c'est l'app qui tient le micro). Elle
 * arrive par `VoiceSearchHost` et repart vers l'écran (`useVoiceQuery`). En
 * mémoire seulement : elle ne survit pas à l'app, et rien ne la journalise.
 */

export interface VoiceQuery {
  /** La phrase, sans la ponctuation que pose la dictée ; `null` : écouter. */
  readonly text: string | null;
  readonly at: number;
}

let pending: VoiceQuery | null = null;
const listeners = new Set<() => void>();

/** `null` : écouter ; sinon la phrase dite. */
export function offerVoiceQuery(text: string | null): void {
  pending = { text: text === null ? null : spokenQuery(text), at: Date.now() };
  for (const listener of [...listeners]) listener();
}

export const peekVoiceQuery = (): VoiceQuery | null => pending;

export function dropVoiceQuery(): void {
  pending = null;
}

export function subscribeVoiceQuery(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/**
 * L'écran de recherche prend la demande : celle qui l'a ouvert, puis chacune de
 * celles faites devant lui. `isShown` : une recherche restée sous une fiche ne
 * prend rien, c'est à `VoiceSearchHost` d'en ouvrir une neuve. Sans `onListen`
 * (l'appareil n'a pas encore dit s'il sait écouter), l'ordre d'écouter attend.
 */
export function useVoiceQuery(isShown: () => boolean, onPhrase: (text: string) => void, onListen: (() => void) | undefined): void {
  const take = useStableHandler(() => {
    const query = pending;
    if (!query || !isShown() || (query.text === null && !onListen)) return;
    pending = null;
    if (query.text === null) onListen?.();
    else if (query.text) onPhrase(query.text);
  });
  useEffect(() => {
    take();
    return subscribeVoiceQuery(take);
  }, [take]);
  // L'appareil vient de répondre : l'ordre qui l'attendait part.
  const ready = onListen !== undefined;
  useEffect(() => {
    if (ready) take();
  }, [ready, take]);
}
