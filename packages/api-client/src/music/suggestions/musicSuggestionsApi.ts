/**
 * Octave — les routes des SUGGESTIONS (vague 4M, contrat `@tentacle-tv/shared/music` › `musicSuggestions.ts`) : la
 * lecture continue (`music.suggestions`) et « Enrichir » une playlist (`music.enrich`). Aucune logique ici.
 */

import {
  MUSIC_SUGGESTION_ROUTES,
  type MusicEnrichState,
  type MusicSuggestionsRequest,
  type MusicSuggestionsResponse,
  type MusicTrack,
} from "@tentacle-tv/shared/music";
import { tentacleApiFetch } from "../../hooks/usePreferences";
import { musicRows } from "../rowsPort";

function at(route: string, params: Record<string, string>): string {
  return Object.entries(params).reduce((path, [name, value]) => path.replace(`:${name}`, encodeURIComponent(value)), route);
}

const json = (method: string, body?: unknown): RequestInit => (body === undefined ? { method } : { method, body: JSON.stringify(body) });

export const musicSuggestionsApi = {
  suggestions: (request: MusicSuggestionsRequest) => tentacleApiFetch<MusicSuggestionsResponse>(MUSIC_SUGGESTION_ROUTES.suggestions, json("POST", request)),
  enrich: (playlistId: string, signal?: AbortSignal) =>
    musicRows({ call: "enrich", id: playlistId, op: "get" }, () => tentacleApiFetch<MusicEnrichState>(at(MUSIC_SUGGESTION_ROUTES.enrich, { id: playlistId }), { signal })),
  setEnrich: (playlistId: string, enabled: boolean) => tentacleApiFetch<MusicEnrichState>(at(MUSIC_SUGGESTION_ROUTES.enrich, { id: playlistId }), json("PUT", { enabled })),
  refresh: (playlistId: string) => tentacleApiFetch<MusicEnrichState>(at(MUSIC_SUGGESTION_ROUTES.enrichRefresh, { id: playlistId }), json("POST")),
  /** La suggestion quitte la liste (le compte vient de l'ajouter à la playlist). */
  dismiss: (playlistId: string, suggestionId: string) =>
    tentacleApiFetch<MusicEnrichState>(at(MUSIC_SUGGESTION_ROUTES.enrichSuggestion, { id: playlistId, suggestionId }), json("DELETE")),
  /** « Ne plus proposer ». */
  block: (playlistId: string, suggestionId: string) =>
    tentacleApiFetch<MusicEnrichState>(at(MUSIC_SUGGESTION_ROUTES.enrichBlock, { id: playlistId, suggestionId }), json("POST")),
};

/** La suite d'une file (lecture continue) : les titres, ou `null` si le serveur ne répond pas (hors ligne, panne). */
export async function fetchMusicSuggestions(request: MusicSuggestionsRequest): Promise<MusicTrack[] | null> {
  try {
    return (await musicSuggestionsApi.suggestions(request)).tracks;
  } catch {
    return null;
  }
}
