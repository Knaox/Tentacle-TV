/**
 * Octave mobile — la pochette PRÊTE d'un titre, d'un album, d'un artiste ou d'une playlist, telle que le moteur la pose sur sa
 * rangée (`octave/rows`). `undefined` : cette rangée ne vient pas de lui.
 */
import type { RowArtwork } from "./artworkSource";

interface DressedRow {
  artwork?: RowArtwork | null;
  covers?: (RowArtwork | null)[];
}

export const artOf = (row: object): RowArtwork | null | undefined => (row as DressedRow).artwork;

/** Les images d'une playlist : les quatre de sa mosaïque du jour, sinon la sienne. */
export function coversOf(playlist: object): readonly (RowArtwork | null)[] | undefined {
  const { covers, artwork } = playlist as DressedRow;
  return covers ?? (artwork === undefined ? undefined : [artwork]);
}
