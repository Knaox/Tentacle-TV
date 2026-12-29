/** Octave mobile — un album, un artiste ou une playlist, tel qu'une feuille le nomme et le montre, et tel que le moteur le reçoit. */
import type { MusicShelfSubject } from "@tentacle-tv/api-client";
import type { OctaveShelfSubject } from "@tentacle-tv/core/generated/octave/OctaveShelfSubject";
import { Artwork } from "../pages/ui/Artwork";
import { LibraryPlaylistArtwork } from "../pages/ui/PlaylistArtwork";

/** L'élément sans ses titres : le moteur n'en lit que la carte. */
export function subjectAsked({ section, item }: MusicShelfSubject): OctaveShelfSubject {
  const { tracks: _tracks, topTracks: _top, albums: _albums, ...card } = item as unknown as Record<string, unknown>;
  return { section, item: card };
}

/** Un appui maintenu a-t-il quelque chose à offrir ? Le moteur l'a posé sur la carte (`menu`). */
export function subjectHasMenu({ section, item }: MusicShelfSubject): boolean {
  const card = section === "playlists" ? item.playlist : item;
  return (card as { menu?: boolean }).menu === true;
}

/** La clé de son cœur (`gestures/hearts`), la même que celle du moteur. */
export function subjectHeartKey({ section, item }: MusicShelfSubject): string {
  const card: { jellyfinId?: string | null; external?: { pluginId: string; id: string } | null } = section === "playlists" ? item.playlist : item;
  if (card.jellyfinId) return `jf:${card.jellyfinId.replace(/-/g, "").toLowerCase()}`;
  return card.external ? `ext:${card.external.pluginId}:${card.external.id}` : "";
}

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
  if (item.kind === "external") return { id: item.playlist.key, url: item.playlist.artworkUrl };
  return { id: item.playlist.jellyfinId, url: coverOf(item.playlist) };
}

/** La première image d'une playlist : celle de sa mosaïque du jour, sinon la sienne. */
export const coverOf = (playlist: { mosaic?: readonly (string | null)[] | null; artworkUrl: string | null }): string | null =>
  playlist.mosaic?.[0] ?? playlist.artworkUrl;

export function SubjectArt({ subject: { section, item }, size }: { subject: MusicShelfSubject; size: number }) {
  if (section === "albums") return <Artwork url={item.artworkUrl} size={size} radius={12} />;
  if (section === "artists") return <Artwork url={item.imageUrl} size={size} round kind="artist" />;
  if (item.kind === "library") return <LibraryPlaylistArtwork playlist={item.playlist} size={size} radius={12} />;
  return <Artwork url={item.playlist.artworkUrl} size={size} radius={12} />;
}
