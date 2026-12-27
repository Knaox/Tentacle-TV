/**
 * Octave mobile — une pochette : sa place RÉSERVÉE à sa taille, un fond calme, un fondu court. Sans image, une icône : jamais
 * une case vide. Ronde pour un artiste. Le cache disque est rangé SANS jeton et, hors ligne, la pochette gardée passe d'abord
 * (`artworkSource.ts`) : celle du titre, ou celle de la même adresse gardée avec un autre (`useShownArtworkUrl`). Une pochette
 * importée est demandée à la taille de sa place (`releaseArtForPixels`).
 */
import { memo, useState } from "react";
import { PixelRatio, StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { Image } from "expo-image";
import { releaseArtForPixels } from "@tentacle-tv/api-client";
import { Icon, useSkin } from "@/kit";
import type { OriginImage } from "@/kit/navigation/originRegistry";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useShownArtworkUrl } from "../../offline/useKeptMusic";
import { useArtworkResolver } from "../env/pagesEnv";
import { artworkSource } from "./artworkSource";

interface ArtworkProps {
  url: string | null | undefined;
  size: number;
  round?: boolean;
  radius?: number;
  kind?: "album" | "artist";
  style?: StyleProp<ViewStyle>;
  /** La pochette gardée sur l'appareil (titre gardé hors ligne), s'il y en a une. */
  localUrl?: string | null;
  /** L'image d'où l'on vient (la même, en petit) : elle tient la place tant que la grande n'est pas là. */
  opening?: OriginImage | null;
}

export const Artwork = memo(function Artwork({ url, size, round, radius = 9, kind = "album", style, localUrl = null, opening = null }: ArtworkProps) {
  const { styles, mode } = useSkin();
  const resolve = useArtworkResolver();
  const offline = useOfflineMode();
  const kept = useShownArtworkUrl(localUrl ? null : url);
  const keptLocal = localUrl ?? (kept !== null && kept !== url ? kept : null);
  const sized = url ? releaseArtForPixels(url, size * PixelRatio.get()) : url;
  const source = artworkSource(resolve(sized), keptLocal, offline);
  const key = source?.cacheKey ?? source?.uri;
  const [broken, setBroken] = useState<string | undefined>();
  const shape = { width: size, height: size, borderRadius: round ? size / 2 : radius };
  return (
    <Animated.View style={[shape, st.frame, style, styles.fill.bg2]}>
      {source && broken !== key ? (
        <Image
          source={source} placeholder={opening} placeholderContentFit="cover" style={StyleSheet.absoluteFill} contentFit="cover" transition={180}
          cachePolicy="memory-disk" recyclingKey={key} onError={() => setBroken(key)} accessible={false}
        />
      ) : (
        <View style={st.empty}><Icon name={kind === "artist" ? "user-regular" : "music_notes-regular"} size={Math.max(16, Math.round(size * 0.32))} tone="ink3" /></View>
      )}
      {/* Une pochette blanche se perd sur une page claire : un filet à l'encre, invisible ailleurs. */}
      {mode === "light" ? <Animated.View pointerEvents="none" style={[st.hairline, { borderRadius: shape.borderRadius }, styles.edge.line]} /> : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  frame: { overflow: "hidden", borderCurve: "continuous" },
  empty: { flex: 1, alignItems: "center", justifyContent: "center" },
  hairline: { ...StyleSheet.absoluteFillObject, borderWidth: StyleSheet.hairlineWidth },
});
