import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { SoftGradient, STAGE_SIZE } from "../background/SoftGradient";
import { PoolLayerView, useLayerPool } from "../motion/LayerStack";
import { useEntrance } from "../motion/useMotion";
import { ZoneBackdrop } from "../previewZone/ZoneBackdrop";
import { alpha, skinColors, type Skin } from "../skin/skin";

/**
 * L'IMAGE DE FOND d'une page, bord à bord, et son SEUL voile : le fond de la
 * peau, plein au pied et à gauche — là où le texte se lit —, absent en haut à
 * droite. Le film garde ses couleurs, le texte son contraste.
 *
 * `uri` : l'image du titre (16:9) ; sans elle, `posterUri` : son affiche calée
 * à droite, fondue dans la page. L'image neuve n'entre qu'une fois chargée,
 * par-dessus l'ancienne (`ZoneBackdrop`) ; à l'arrivée sur la page, elle se
 * pose. À placer en absolu, en premier enfant de la page : elle ne prend ni
 * place ni focus.
 */
export interface SceneArtProps {
  uri?: string | null;
  posterUri?: string | null;
  skin: Skin;
  /** La hauteur couverte : l'écran entier par défaut. */
  height?: number;
}

const POSTER_WIDTH = 900;
/** Le débord de l'affiche dans son cadre : ses bords, souvent blancs, sortent. */
const POSTER_SCALE = 1.16;
const WIDE = { h: [[0.92, 0], [0.7, 0.3], [0, 0.66]], v: [[0, 0.34], [0.2, 0.48], [0.82, 0.76], [1, 0.97]] } as const;
const TALL = { h: [[1, 0], [0.5, 0.38], [0, 0.74]], v: [[0, 0.56], [1, 0.98]] } as const;
const FROM_LEFT = { start: { x: 0, y: 0.5 }, end: { x: 1, y: 0.5 } } as const;

/** Les deux dégradés du voile : depuis la gauche, et depuis le pied. */
const Veil = memo(function Veil({ color, stops, width, height }: { color: string; stops: typeof WIDE | typeof TALL; width: number; height: number }) {
  const shades = (axis: readonly (readonly [number, number])[]) => ({ colors: axis.map(([a]) => alpha(color, a)), locations: axis.map(([, at]) => at) });
  return (
    <>
      <SoftGradient width={width} height={height} {...shades(stops.h)} {...FROM_LEFT} />
      <SoftGradient width={width} height={height} {...shades(stops.v)} />
    </>
  );
});

export const SceneArt = memo(function SceneArt({ uri, posterUri, skin, height = STAGE_SIZE.height }: SceneArtProps) {
  const color = skinColors(skin).bg;
  const veils = useLayerPool(color, color, 3);
  const settled = useEntrance("settle");
  const settle = useAnimatedStyle(() => ({ transform: [{ scale: TV_MOTION.image.settleScale - (TV_MOTION.image.settleScale - 1) * settled.value }] }));
  const tall = !uri && !!posterUri;
  if (!uri && !posterUri) return null;
  const width = tall ? POSTER_WIDTH : STAGE_SIZE.width;
  return (
    <View pointerEvents="none" style={[styles.frame, { width, height }, tall ? styles.right : styles.left]}>
      <Animated.View style={[StyleSheet.absoluteFill, settle]}>
        {uri ? <ZoneBackdrop uri={uri} /> : null}
        {tall ? <Image key={posterUri} source={{ uri: posterUri as string }} style={[StyleSheet.absoluteFill, styles.poster]} resizeMode="cover" /> : null}
      </Animated.View>
      {veils.map((layer) => (
        <PoolLayerView key={layer.slot} present={layer.present} motion="hero">
          <Veil color={layer.item} stops={tall ? TALL : WIDE} width={width} height={height} />
        </PoolLayerView>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  frame: { position: "absolute", top: 0, overflow: "hidden" },
  left: { left: 0 },
  right: { right: 0 },
  poster: { transform: [{ scale: POSTER_SCALE }], transformOrigin: "50% 30%" },
});
