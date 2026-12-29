/** Octave mobile — ce que montre la page d'un album : ses titres, à qui ils sont, et ses disques. */
import { useEffect, useMemo } from "react";
import { useRouter } from "expo-router";
import { useMusicAlbumEntity, useRecordMusicVisit } from "@tentacle-tv/api-client";
import { albumPreview, inDiscOrder } from "@tentacle-tv/shared/octave";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { useImportedLibraryFollow } from "../../releases/useImportedLibraryFollow";
import { libraryAlbumOf } from "../env/owned";
import { useDeviceStore, useOctaveOwner, useOctavePagesProvider } from "../env/pagesEnv";
import { useRowsProbe } from "../env/rowPlayability";

export type AlbumRow = { kind: "disc"; disc: number } | { kind: "track"; track: MusicTrack; index: number };

export function useAlbumPage(id: string) {
  const router = useRouter();
  const provider = useOctavePagesProvider();
  const album = useMusicAlbumEntity(provider, id, albumPreview);
  const { data } = album;
  const { ordered: tracks, discs } = useMemo(() => inDiscOrder(data?.tracks ?? []), [data]);
  const libraryAlbumId = libraryAlbumOf(data);
  useRecordMusicVisit(useDeviceStore(), useOctaveOwner(), "album", album.isPlaceholder || libraryAlbumId ? undefined : data);
  // Les titres pas encore sus : sondés à l'affichage, l'état arrive sur place.
  useRowsProbe(tracks);
  // Entièrement dans la bibliothèque : sa vue, à sa place dans l'historique.
  useEffect(() => {
    if (libraryAlbumId) router.replace(octavePaths.album(libraryAlbumId) as never);
  }, [libraryAlbumId, router]);
  // Une sortie importée entrée dans la bibliothèque : sa page à elle ; en route : relue.
  useImportedLibraryFollow(data, album.refetch);
  const rows = useMemo<AlbumRow[]>(() => tracks.flatMap((track, index) => {
    const first = discs.length > 1 && (index === 0 || tracks[index - 1]?.discNumber !== track.discNumber);
    const row = { kind: "track" as const, track, index };
    return first ? [{ kind: "disc" as const, disc: track.discNumber ?? 1 }, row] : [row];
  }), [discs.length, tracks]);
  return { album, data, tracks, rows, preview: album.isPending || album.isPlaceholder };
}
