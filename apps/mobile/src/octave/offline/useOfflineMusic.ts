/** Octave (mobile) — chercher sans réseau, dans la musique gardée : le moteur parcourt et classe (`octave.kept › search`). */
import type { KeptFound } from "@tentacle-tv/core/generated/octave/KeptFound";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { useKept } from "./askKept";

export { useTrackPlayable } from "./useKeptMusic";

export interface KeptSearch extends Omit<KeptFound, "tracks"> {
  tracks: MusicTrack[];
  /** La réponse n'est pas encore là. */
  pending: boolean;
}

export function useKeptSearch(query: string): KeptSearch {
  const { data, status } = useKept<"search">({ what: "search", q: query });
  return { tracks: (data?.tracks ?? []) as unknown as MusicTrack[], collections: data?.collections ?? [], pending: status === "loading" };
}
