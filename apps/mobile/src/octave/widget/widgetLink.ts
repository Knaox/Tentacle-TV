/**
 * Ce qu'un widget d'Octave demande à l'app (`OctaveLinks`, `targets/TransferLiveActivity/OctaveWidgetParts.swift`) : reprendre la
 * dernière écoute, ou lancer une playlist. La demande se garde en mémoire, le temps que la musique soit prête. Module PUR.
 */

export type WidgetAsk = { kind: "resume" } | { kind: "playlist"; id: string };

/** ⚠️ Ces adresses traversent la chaîne (le widget, un autre processus) : jamais renommées d'un seul côté. */
const RESUME = /^tentacle:\/\/octave-resume\/?$/;
const PLAY = /^tentacle:\/\/octave-play\/?\?playlist=([^&]+)$/;

export function widgetAskOf(path: string): WidgetAsk | null {
  if (RESUME.test(path)) return { kind: "resume" };
  const id = PLAY.exec(path)?.[1];
  if (!id) return null;
  try {
    return { kind: "playlist", id: decodeURIComponent(id) };
  } catch {
    return null;
  }
}

let waiting: WidgetAsk | null = null;
const listeners = new Set<() => void>();

const put = (next: WidgetAsk | null): void => {
  waiting = next;
  listeners.forEach((tell) => tell());
};

/**
 * Le lien d'un widget, retenu ; `false` s'il n'en est pas un. Un seul attend : le dernier gagne.
 */
export function keepWidgetAsk(path: string): boolean {
  const ask = widgetAskOf(path);
  if (ask) put(ask);
  return ask !== null;
}

/** La demande en attente, prise une seule fois. */
export function takeWidgetAsk(): WidgetAsk | null {
  const ask = waiting;
  if (ask) put(null);
  return ask;
}

export const widgetAsks = {
  get: (): WidgetAsk | null => waiting,
  subscribe: (tell: () => void): (() => void) => {
    listeners.add(tell);
    return () => { listeners.delete(tell); };
  },
};
