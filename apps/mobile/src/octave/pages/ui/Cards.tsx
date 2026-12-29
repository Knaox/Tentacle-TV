/**
 * Octave mobile — les cartes d'étagère : album, artiste, playlist. Un toucher ouvre la page, la pochette devient la page et y
 * revient ; un appui maintenu ouvre sa feuille, quand elle en a une. Un album qui ne se LIT pas est pâli, le dit sur sa pochette,
 * et le toucher ouvre sa feuille au lieu de sa page. Un album d'ailleurs que la bibliothèque a le dit au coin ; une sortie
 * importée aussi.
 */
import { memo, useCallback, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { openUnavailableAlbum, useCorePrefetch, useMusicPending } from "@tentacle-tv/api-client";
import { isUnavailableAlbum, playlistTrackTotal } from "@tentacle-tv/shared/octave";
import { entityTarget } from "@tentacle-tv/shared/octave/mode";
import { playlistCoverUrls, type ExternalMusicPlaylist, type MusicAlbum, type MusicArtist, type MusicPlaylist } from "@tentacle-tv/shared/music";
import { Press, Txt } from "@/kit";
import { Origin } from "@/kit/navigation/Origin";
import { useCollectionLongPress } from "../../collections/useCollectionLongPress";
import type { CollectionSheetShelf } from "../../collections/collectionSheetStore";
import { entityIntent } from "../entity/entityPage";
import { rememberAlbumPreview } from "../env/albumPreviews";
import { useOctaveNav } from "../env/nav";
import type { AlbumOwnership } from "../env/owned";
import { useArtworkResolver, useOctavePagesProvider } from "../env/pagesEnv";
import { Artwork } from "./Artwork";
import { CoverTag } from "./CoverTag";
import { LibraryPlaylistArtwork } from "./PlaylistArtwork";
import { artOf } from "./rowArt";
import { aimCover } from "./useCoverFace";

/** La vue d'un album ou d'un artiste hors bibliothèque demandée au toucher, avant la navigation. */
export function useOpenWarmup() {
  const { i18n } = useTranslation();
  const ahead = useCorePrefetch();
  return (kind: "album" | "artist", target: string) => void ahead(entityIntent(kind, target, i18n.language));
}

/** Une carte montrée dans une rubrique de la bibliothèque : l'ordre s'y règle (« Mettre en haut », « Réordonner »). */
export interface CardShelfContext {
  shelf?: CollectionSheetShelf;
  onReorder?: () => void;
}

const RADIUS = 16;

interface CardProps {
  width: number;
  title: string;
  note?: string | null;
  /** « album:<cible> » : la page part de cette image. */
  origin?: string | null;
  image?: string | null;
  round?: boolean;
  faded?: boolean;
  label?: string;
  onPress: () => void;
  onLongPress?: () => void;
  /** Le doigt se pose : les couleurs de la page se préparent (`id`, `url` de sa pochette). */
  aim?: { id: string; url: string | null | undefined };
  children: ReactNode;
}

/** La forme commune : l'image, son nom, une ligne. */
export const CoverCard = memo(function CoverCard({ width, title, note, origin, image, round, faded, label, onPress, onLongPress, aim, children }: CardProps) {
  const { t } = useTranslation("music");
  const resolve = useArtworkResolver();
  const lit = useCallback(() => { if (aim) aimCover(aim.id, aim.url, resolve); }, [aim, resolve]);
  return (
    <Press label={label ?? [title, note].filter(Boolean).join(", ")} onPress={onPress} onPressIn={lit} onLongPress={onLongPress} holdLabel={onLongPress ? t("listening.more") : undefined} style={{ width }}>
      <Origin id={origin ?? null} image={image} radius={round ? width / 2 : RADIUS} style={faded ? st.faded : undefined}>{children}</Origin>
      <Txt kind="card" tone={faded ? "ink2" : "ink"} lines={1} center={round} style={st.name}>{title}</Txt>
      {note ? <Txt kind="cardNote" tone="ink3" lines={1} center={round}>{note}</Txt> : null}
    </Press>
  );
});

export const AlbumCard = memo(function AlbumCard({ album, width, onLongPress, ownership = null, menu }: { album: MusicAlbum; width: number; onLongPress?: () => void; ownership?: AlbumOwnership | null; menu?: CardShelfContext }) {
  const { t } = useTranslation("music");
  const { t: ti } = useTranslation("musicReleases");
  const nav = useOctaveNav();
  const warm = useOpenWarmup();
  const subject = useMemo(() => ({ section: "albums" as const, item: album }), [album]);
  const sheet = useCollectionLongPress(subject, menu?.shelf, menu?.onReorder);
  const unreadable = isUnavailableAlbum(album, ownership);
  const target = entityTarget(album);
  const note = album.artists.map((artist) => artist.name).join(", ") || (album.year ? String(album.year) : null);
  const aim = useMemo(() => ({ id: album.key, url: album.artworkUrl }), [album]);
  // Une sortie importée sans écoute publique : pâlie, mais sa page s'ouvre (ses titres, d'où elle vient).
  const closed = unreadable && !album.imported;
  const open = () => {
    if (closed) return openUnavailableAlbum(album);
    if (target && !album.jellyfinId) {
      rememberAlbumPreview(target, album);
      // La vue part AVANT la navigation ; jamais au doigt posé : faire défiler une rangée coûterait une requête à l'extension.
      warm("album", target);
    }
    nav.album(album);
  };
  const tag = closed ? <CoverTag icon="cloud_slash-regular">{t("unavailableAlbum.badge")}</CoverTag>
    : album.imported ? <CoverTag icon="upload_simple-regular" label={ti("badgeHint")}>{ti("badge")}</CoverTag>
    : ownership === "partial" ? <CoverTag icon="books-fill" label={t("availability.albumPartial")}>{t("availability.partlyShort")}</CoverTag>
    : ownership ? <CoverTag icon="books-fill" label={t("availability.albumFull")} /> : null;
  return (
    <CoverCard
      width={width} title={album.title} note={note} origin={target && !closed ? `album:${target}` : null} image={album.artworkUrl} aim={aim} faded={unreadable}
      label={closed ? t("unavailableAlbum.cardLabel", { title: album.title }) : undefined} onPress={open} onLongPress={closed ? undefined : (onLongPress ?? sheet)}
    >
      <Artwork url={album.artworkUrl} art={artOf(album)} size={width} radius={RADIUS} />
      {tag}
    </CoverCard>
  );
});

export const ArtistCard = memo(function ArtistCard({ artist, width, menu }: { artist: MusicArtist; width: number; menu?: CardShelfContext }) {
  const nav = useOctaveNav();
  const warm = useOpenWarmup();
  const subject = useMemo(() => ({ section: "artists" as const, item: artist }), [artist]);
  const sheet = useCollectionLongPress(subject, menu?.shelf, menu?.onReorder);
  const target = entityTarget(artist);
  const aim = useMemo(() => ({ id: artist.key, url: artist.imageUrl }), [artist]);
  const open = () => {
    if (target && !artist.jellyfinId) warm("artist", target);
    nav.artist(artist);
  };
  return (
    <CoverCard width={width} title={artist.name} origin={target ? `artist:${target}` : null} image={artist.imageUrl} round aim={aim} onPress={open} onLongPress={sheet}>
      <Artwork url={artist.imageUrl} art={artOf(artist)} size={width} round kind="artist" />
    </CoverCard>
  );
});

/** Les ajouts hors bibliothèque en attente comptent, comme sur la page de la playlist. */
export function usePlaylistCount(playlist: MusicPlaylist): string {
  const { t } = useTranslation("music");
  const { data } = useMusicPending(useOctavePagesProvider());
  return t("count.tracks", { count: playlistTrackTotal(playlist.trackCount, data.items, playlist.jellyfinId) });
}

export const PlaylistCard = memo(function PlaylistCard({ playlist, width, menu }: { playlist: MusicPlaylist; width: number; menu?: CardShelfContext }) {
  const nav = useOctaveNav();
  const subject = useMemo(() => ({ section: "playlists" as const, item: { kind: "library" as const, playlist } }), [playlist]);
  const sheet = useCollectionLongPress(subject, menu?.shelf, menu?.onReorder);
  const cover = playlistCoverUrls(playlist)[0] ?? null;
  const aim = useMemo(() => ({ id: playlist.jellyfinId, url: cover }), [playlist.jellyfinId, cover]);
  return (
    <CoverCard width={width} title={playlist.name} note={usePlaylistCount(playlist)} origin={`playlist:${playlist.jellyfinId}`} image={playlist.artworkUrl} aim={aim} onPress={() => nav.playlist(playlist.jellyfinId)} onLongPress={sheet}>
      <LibraryPlaylistArtwork playlist={playlist} size={width} radius={RADIUS} />
    </CoverCard>
  );
});

/** L'instantané gardé avec le favori d'une playlist d'extension : la forme de la carte, sans ses titres. */
export function externalSubject({ key, external, title, owner, trackCount, artworkUrl }: ExternalMusicPlaylist) {
  return { section: "playlists" as const, item: { kind: "external" as const, playlist: { key, external, title, owner, trackCount, artworkUrl } } };
}

export const ExternalPlaylistCard = memo(function ExternalPlaylistCard({ playlist, width, menu }: { playlist: ExternalMusicPlaylist; width: number; menu?: CardShelfContext }) {
  const nav = useOctaveNav();
  const sheet = useCollectionLongPress(useMemo(() => externalSubject(playlist), [playlist]), menu?.shelf, menu?.onReorder);
  const aim = useMemo(() => ({ id: playlist.key, url: playlist.artworkUrl }), [playlist]);
  return (
    <CoverCard width={width} title={playlist.title} note={playlist.owner} aim={aim} onPress={() => nav.externalPlaylist(playlist.key)} onLongPress={sheet}>
      <View><Artwork url={playlist.artworkUrl} art={artOf(playlist)} size={width} radius={RADIUS} /></View>
    </CoverCard>
  );
});

const st = StyleSheet.create({
  faded: { opacity: 0.5 },
  name: { marginTop: 9 },
});
