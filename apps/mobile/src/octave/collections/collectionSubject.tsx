/** Octave mobile — un album, un artiste ou une playlist, tel qu'une feuille le nomme et le montre. */
import type { MusicShelfSubject } from "@tentacle-tv/api-client";
import { playlistCoverUrls } from "@tentacle-tv/shared/music";
import { Artwork } from "../pages/ui/Artwork";
import { LibraryPlaylistArtwork } from "../pages/ui/PlaylistArtwork";

export function subjectName({ section, item }: MusicShelfSubject): string {
  if (section === "albums") return item.title;
  if (section === "artists") return item.name;
  return item.kind === "library" ? item.playlist.name : item.playlist.title;
}

export function subjectNote({ section, item }: MusicShelfSubject, t: (key: string) => string): string {
  if (section === "albums") return item.artists.map((artist) => artist.name).join(", ") || t("search.kindAlbum");
  if (section === "artists") return t("search.kindArtist");
  return (item.kind === "external" && item.playlist.owner) || t("playlist.kicker");
}

/** L'image dont la feuille prend les couleurs. */
export function subjectPicture({ section, item }: MusicShelfSubject): { id: string; url: string | null } {
  if (section === "albums") return { id: item.key, url: item.artworkUrl };
  if (section === "artists") return { id: item.key, url: item.imageUrl };
  return item.kind === "library" ? { id: item.playlist.jellyfinId, url: playlistCoverUrls(item.playlist)[0] ?? null } : { id: item.playlist.key, url: item.playlist.artworkUrl };
}

export function SubjectArt({ subject: { section, item }, size }: { subject: MusicShelfSubject; size: number }) {
  if (section === "albums") return <Artwork url={item.artworkUrl} size={size} radius={12} />;
  if (section === "artists") return <Artwork url={item.imageUrl} size={size} round kind="artist" />;
  if (item.kind === "library") return <LibraryPlaylistArtwork playlist={item.playlist} size={size} radius={12} />;
  return <Artwork url={item.playlist.artworkUrl} size={size} radius={12} />;
}
