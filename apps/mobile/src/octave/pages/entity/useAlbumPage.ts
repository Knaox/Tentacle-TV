/** Octave mobile — ce que montre la page d'un album : la vue du moteur, ou ce que sa carte montrait le temps qu'elle arrive. */
import { useEffect, useMemo } from "react";
import { useRouter } from "expo-router";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";
import { useImportedLibraryFollow } from "../../releases/useImportedLibraryFollow";
import { albumPreview } from "../env/albumPreviews";
import { useRowsProbe } from "../env/rowPlayability";
import { albumRows, type AlbumRow } from "./albumRows";
import { useEntityPage, useVisited } from "./entityPage";

const NO_TRACKS: MusicTrack[] = [];

/** La tête de la page, d'après la carte seule. */
const headOf = (album: MusicAlbum) => ({
  title: album.title, artworkUrl: album.artworkUrl, byline: album.artists.map((artist) => artist.name).join(", "),
  year: album.year != null ? String(album.year) : (album.releaseDate?.slice(0, 4) ?? null),
});

export function useAlbumPage(id: string) {
  const router = useRouter();
  const page = useEntityPage("album", id);
  const { view, pending, reload } = page;
  const shown = useMemo(() => (pending ? albumPreview(id) : undefined), [id, pending]);
  const data = view?.item ?? shown;
  const head = useMemo(() => view ?? (shown && headOf(shown)), [shown, view]);
  const tracks = view?.tracks ?? NO_TRACKS;
  const libraryAlbum = view?.libraryAlbum ?? null;
  useVisited("album", libraryAlbum ? null : view?.item);
  // Les titres pas encore sus : sondés à l'affichage, l'état arrive sur place.
  useRowsProbe(tracks);
  // Entièrement dans la bibliothèque : sa vue, à sa place dans l'historique.
  useEffect(() => {
    if (libraryAlbum) router.replace(octavePaths.album(libraryAlbum) as never);
  }, [libraryAlbum, router]);
  // Une sortie importée entrée dans la bibliothèque : sa page à elle ; en route : relue.
  const imported = useMemo(() => view && { ...view.item, tracks: view.tracks }, [view]);
  useImportedLibraryFollow(imported, reload);
  const rows = useMemo<AlbumRow[]>(() => (view ? albumRows(view) : []), [view]);
  return { page, view, data, head, tracks, rows, preview: !view };
}
