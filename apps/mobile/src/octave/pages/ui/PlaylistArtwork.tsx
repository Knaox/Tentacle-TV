/**
 * Octave mobile — la jaquette d'une playlist, la même qu'au bureau (`playlistCover.ts`, shared) : la mosaïque du jour en 2 × 2
 * que le CADRE arrondit, ou une seule pochette. Hors ligne, « Sur cet appareil » passe les pochettes gardées (`null` : absente du
 * disque). Décorative : le nom est écrit à côté.
 */
import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { playlistCoverLayout, playlistCoverUrls, type MusicPlaylist } from "@tentacle-tv/shared/music";
import { Artwork } from "./Artwork";

interface PlaylistArtworkProps {
  urls: readonly (string | null)[];
  size: number;
  radius?: number;
  style?: StyleProp<ViewStyle>;
}

export const PlaylistArtwork = memo(function PlaylistArtwork({ urls, size, radius = 16, style }: PlaylistArtworkProps) {
  const layout = playlistCoverLayout(urls);
  if (layout.kind === "single") return <Artwork url={layout.url} size={size} radius={radius} style={style} />;
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={[st.frame, { width: size, height: size, borderRadius: radius }, style]}>
      {layout.cells.map((url, cell) => <Artwork key={`${cell}:${url ?? ""}`} url={url} size={size / 2} radius={0} />)}
    </View>
  );
});

/** La jaquette d'une playlist de la bibliothèque : sa mosaïque du jour, sinon son image. */
export const LibraryPlaylistArtwork = memo(function LibraryPlaylistArtwork({ playlist, ...rest }: Omit<PlaylistArtworkProps, "urls"> & { playlist: Pick<MusicPlaylist, "mosaic" | "artworkUrl"> }) {
  return <PlaylistArtwork urls={playlistCoverUrls(playlist)} {...rest} />;
});

const st = StyleSheet.create({
  frame: { flexDirection: "row", flexWrap: "wrap", overflow: "hidden", borderCurve: "continuous" },
});
