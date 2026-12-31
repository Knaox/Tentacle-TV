/**
 * Octave mobile — ce que propose la frappe (`octave.searchSuggest`) : tout de suite d'après ce que le moteur sait déjà, puis
 * complété (`octave.searchSuggested`). `link` : un lien de titre vient d'être collé, il se valide de lui-même.
 */
import { useEffect, useState } from "react";
import { askCore, useCoreEvent, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveSuggestTold } from "@tentacle-tv/core/generated/octave/OctaveSuggestTold";

export interface SearchSuggestion {
  /** Stable d'une frappe à l'autre. */
  id: string;
  kind: "recent" | "artist" | "track" | "album";
  /** Ce qui part dans la recherche. */
  text: string;
  title: string;
  subtitle: string | null;
  /** Un titre que l'extension sait illisible. */
  unplayable?: string;
}

const NONE: readonly SearchSuggestion[] = [];

/** `draft` vide : rien à proposer. `turn` avance quand l'historique change : la liste se redemande. */
export function useSuggestions(draft: string, turn: number): { suggestions: readonly SearchSuggestion[]; link: boolean } {
  const [told, setTold] = useState<OctaveSuggestTold | null>(null);
  useEffect(() => {
    if (!draft) return setTold(null);
    let mine = true;
    void whenCoreDoorSettled()
      .then((door) => door && askCore(door, { domain: "octave", type: "searchSuggest", draft }))
      .then((answer) => { if (mine && answer?.ok) setTold(answer.data); });
    return () => { mine = false; };
  }, [draft, turn]);
  useCoreEvent("octave", "searchSuggested", (event) => setTold((known) => (event.told.draft === draft ? event.told : known)));
  // La liste de la lettre d'avant reste le temps que la suivante arrive.
  if (!draft || !told?.draft) return { suggestions: NONE, link: false };
  return { suggestions: told.suggestions as unknown as SearchSuggestion[], link: told.link && told.draft === draft };
}
