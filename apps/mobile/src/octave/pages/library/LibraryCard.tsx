/**
 * Octave mobile — un élément de la bibliothèque : en carte (les albums ; tout, sur tablette), ou en ligne (les playlists et les
 * artistes au téléphone : un nom se lit mieux). Avec la rubrique où il vit : son appui maintenu y offre « Mettre en haut » et
 * « Réordonner ». Et le même, en rangée du mode « Réordonner ».
 */
import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import type { ShelfReorderItem } from "../../collections/reorder/ShelfReorderList";
import { useCollectionLongPress } from "../../collections/useCollectionLongPress";
import { SharedMark } from "../../playlists/members/SharedMark";
import { entityTarget } from "../../route/octavePaths";
import { useOctaveNav } from "../env/nav";
import { useArtworkResolver } from "../env/pagesEnv";
import { Artwork } from "../ui/Artwork";
import { AlbumCard, ArtistCard, ExternalPlaylistCard, externalSubject, PlaylistCard, usePlaylistCount, type CardShelfContext } from "../ui/Cards";
import { LibraryPlaylistArtwork } from "../ui/PlaylistArtwork";
import { artOf } from "../ui/rowArt";
import { aimCover } from "../ui/useCoverFace";
import { CollectionRow, ROW_ART } from "./CollectionRow";
import type { LibraryItem } from "./libraryRows";

export const LibraryCard = memo(function LibraryCard({ item, width, menu }: { item: LibraryItem; width: number; menu?: CardShelfContext }) {
  if (item.kind === "album") return <AlbumCard album={item.album} width={width} menu={menu} />;
  if (item.kind === "artist") return <ArtistCard artist={item.artist} width={width} menu={menu} />;
  if (item.entry.kind === "library") return <PlaylistCard playlist={item.entry.playlist} width={width} menu={menu} />;
  return <ExternalPlaylistCard playlist={item.entry.playlist} width={width} menu={menu} />;
});

export const LibraryLine = memo(function LibraryLine({ item, menu }: { item: LibraryItem; menu?: CardShelfContext }) {
  const nav = useOctaveNav();
  const resolve = useArtworkResolver();
  const subject = useMemo(() => {
    if (item.kind === "album") return { section: "albums" as const, item: item.album };
    if (item.kind === "artist") return { section: "artists" as const, item: item.artist };
    return item.entry.kind === "library" ? { section: "playlists" as const, item: { kind: "library" as const, playlist: item.entry.playlist } } : externalSubject(item.entry.playlist);
  }, [item]);
  const hold = useCollectionLongPress(subject, menu?.shelf, menu?.onReorder);
  if (item.kind === "album") return null;
  if (item.kind === "artist") {
    const { artist } = item;
    const target = entityTarget(artist);
    return (
      <CollectionRow
        title={artist.name} art={<Artwork url={artist.imageUrl} art={artOf(artist)} size={ROW_ART} round kind="artist" />} origin={target ? `artist:${target}` : null} image={artist.imageUrl} radius={ROW_ART / 2}
        onPress={() => nav.artist(artist)} onPressIn={() => aimCover(artist.key, artist.imageUrl, resolve)} onLongPress={hold}
      />
    );
  }
  if (item.entry.kind === "library") return <PlaylistLine playlist={item.entry.playlist} onLongPress={hold} />;
  const { playlist } = item.entry;
  return <CollectionRow title={playlist.title} note={playlist.owner} art={<Artwork url={playlist.artworkUrl} art={artOf(playlist)} size={ROW_ART} radius={11} />} onPress={() => nav.externalPlaylist(playlist.key)} onLongPress={hold} />;
});

function PlaylistLine({ playlist, onLongPress }: { playlist: MusicPlaylist; onLongPress?: () => void }) {
  const nav = useOctaveNav();
  const resolve = useArtworkResolver();
  const count = usePlaylistCount(playlist);
  return (
    <CollectionRow
      title={playlist.name} note={count} aside={<SharedMark playlist={playlist} />} origin={`playlist:${playlist.jellyfinId}`} image={playlist.artworkUrl}
      art={<LibraryPlaylistArtwork playlist={playlist} size={ROW_ART} radius={11} />}
      onPress={() => nav.playlist(playlist.jellyfinId)} onPressIn={() => aimCover(playlist.jellyfinId, playlist.mosaic?.[0] ?? playlist.artworkUrl, resolve)} onLongPress={onLongPress}
    />
  );
}

const ART = 46;

/** La rangée du mode « Réordonner » : l'image, le nom, et ce qu'il est. */
export function useReorderItemOf(): (item: LibraryItem) => ShelfReorderItem {
  const { t } = useTranslation("music");
  return (item) => {
    const { key } = item;
    if (item.kind === "album") {
      return { key, art: <Artwork url={item.album.artworkUrl} art={artOf(item.album)} size={ART} />, name: item.album.title, subtitle: item.album.artists.map((artist) => artist.name).join(", ") || null };
    }
    if (item.kind === "artist") {
      return { key, art: <Artwork url={item.artist.imageUrl} art={artOf(item.artist)} size={ART} round kind="artist" />, name: item.artist.name, subtitle: t("search.kindArtist") };
    }
    if (item.entry.kind === "library") {
      const { playlist } = item.entry;
      return { key, name: playlist.name, subtitle: t("count.tracks", { count: playlist.trackCount ?? 0 }), art: <LibraryPlaylistArtwork playlist={playlist} size={ART} radius={9} /> };
    }
    const { playlist } = item.entry;
    return { key, name: playlist.title, subtitle: playlist.owner, art: <Artwork url={playlist.artworkUrl} art={artOf(playlist)} size={ART} /> };
  };
}
