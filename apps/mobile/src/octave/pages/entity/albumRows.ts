/** Octave mobile — la liste d'un album : ses titres, chaque disque annoncé quand il y en a plusieurs (le moteur dit où ils commencent). */
import type { OctaveDiscStart } from "@tentacle-tv/core/generated/octave/OctaveDiscStart";
import type { MusicTrack } from "@tentacle-tv/shared/music";

export type AlbumRow = { kind: "disc"; disc: number } | { kind: "track"; track: MusicTrack; index: number };

export function albumRows({ tracks, discs }: { tracks: readonly MusicTrack[]; discs: readonly OctaveDiscStart[] }): AlbumRow[] {
  const starts = new Map(discs.map(({ at, disc }) => [at, disc]));
  return tracks.flatMap((track, index) => {
    const row = { kind: "track" as const, track, index };
    const disc = starts.get(index);
    return disc === undefined ? [row] : [{ kind: "disc" as const, disc }, row];
  });
}
