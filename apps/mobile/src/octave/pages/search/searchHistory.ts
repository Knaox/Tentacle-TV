/** Octave mobile — les gestes de l'historique de la recherche : le moteur les montre, les range et les envoie au compte. */
import { useMemo } from "react";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { MusicSearchHistoryForget } from "@tentacle-tv/core/generated/octave/MusicSearchHistoryForget";

export interface SearchHistoryGestures {
  /** Une recherche validée passe en tête. */
  remember: (text: string) => void;
  forgetQuery: (text: string) => void;
  forgetTrack: (key: string) => void;
  clearAll: () => void;
}

/** `done` : l'historique vient de changer. */
export function useSearchHistory(done?: () => void): SearchHistoryGestures {
  const { run: remember } = useCoreGesture({ ask: (text: string) => ({ domain: "octave", type: "searchRemember", text }), done });
  const { run: forget } = useCoreGesture({ ask: (what: MusicSearchHistoryForget) => ({ domain: "octave", type: "searchForget", what }), done });
  return useMemo(() => ({
    remember: (text) => void remember(text),
    forgetQuery: (text) => void forget({ kind: "query", text }),
    forgetTrack: (key) => void forget({ kind: "track", key }),
    clearAll: () => void forget({ kind: "all" }),
  }), [forget, remember]);
}
