/**
 * Octave mobile — ce que la bibliothèque a DÉJÀ parmi ce qui est montré d'ailleurs. Le moteur l'a reconnu en rendant la liste
 * (`octave/rows/owned.rs`), et mis à sa place dans une page comme dans une recherche ; ici, on lit la pastille d'un album.
 * Une attente d'une playlist se demande pour SA liste (`octave.waitingOwned`).
 */
import { useMemo } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";
import { libraryFirst, type ListRow } from "@tentacle-tv/shared/octave";

/** `full` : l'album de la bibliothèque ; `partial` : celui d'ailleurs, dont une partie est déjà là. */
export type AlbumOwnership = "full" | "partial";

/** Un album, et sa pastille. */
export const ownershipOf = (album: MusicAlbum): AlbumOwnership | null => (album as MusicAlbum & { ownership?: AlbumOwnership }).ownership ?? null;

/** « Jellyfin fait foi » : une attente de cette liste (« liked », une playlist) que la bibliothèque a se montre comme elle. */
export function useLibraryFirstRows(list: string, rows: readonly ListRow[]): readonly ListRow[] {
  const waiting = rows.some((row) => row.pending);
  const { data } = useCoreQuery(waiting ? { domain: "octave", type: "waitingOwned", list } : null);
  return useMemo(() => (data?.length ? libraryFirst(rows, new Map(data.map(({ key, track }) => [key, track as unknown as MusicTrack]))) : rows), [data, rows]);
}
