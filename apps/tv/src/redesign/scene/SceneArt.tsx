import { memo, useCallback, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../background/SoftGradient";
import { PoolLayerView, useLayerPool } from "../motion/LayerStack";
import { ArrivalArt, useVeilArrival } from "../motion/ArrivalPage";
import { ZoneBackdrop } from "../previewZone/ZoneBackdrop";
import { alpha, type Skin } from "../skin/skin";
import { useSkinColors } from "../skin/SkinProvider";

/**
 * L'IMAGE DE FOND d'une page, bord à bord, et son SEUL voile : le fond de la
 * peau, plein au pied et à gauche — là où le texte se lit —, absent en haut à
 * droite. Le film garde ses couleurs, le texte son contraste.
 *
 * `uri` : l'image du titre (16:9) ; sans elle, `posterUri` : son affiche calée
 * à droite, fondue dans la page. L'image neuve n'entre qu'une fois chargée,
 * par-dessus l'ancienne (`ZoneBackdrop`) ; à l'arrivée sur la page, elle se
 * pose, ou s'envole de la carte d'où l'on vient (`motion/ArrivalPage`). À placer
 * en absolu, en premier enfant de la page : elle ne prend ni place ni focus.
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

/** Le voile d'une image de fond bord à bord, seul : à donner à `ArrivalPage` (`veil`), pour qu'il vole avec elle. */
export const SceneVeil = memo(function SceneVeil({ skin, height = STAGE_SIZE.height }: { skin: Skin; height?: number }) {
  return <Veil color={useSkinColors(skin).bg} stops={WIDE} width={STAGE_SIZE.width} height={height} />;
});

export const SceneArt = memo(function SceneArt({ uri, posterUri, skin, height = STAGE_SIZE.height }: SceneArtProps) {
  const color = useSkinColors(skin).bg;
  const veils = useLayerPool(color, color, 3);
  const veil = useVeilArrival();
  const veiled = useAnimatedStyle(() => ({ opacity: veil.value }));
  const [ready, setReady] = useState(false);
  const onShown = useCallback(() => setReady(true), []);
  const tall = !uri && !!posterUri;
  if (!uri && !posterUri) return null;
  const width = tall ? POSTER_WIDTH : STAGE_SIZE.width;
  return (
    <View pointerEvents="none" style={[styles.frame, { width, height }, tall ? styles.right : styles.left]}>
      <ArrivalArt ready={ready}>
        {uri ? <ZoneBackdrop uri={uri} onShown={onShown} /> : null}
        {tall ? <Image key={posterUri} source={{ uri: posterUri as string }} style={[StyleSheet.absoluteFill, styles.poster]} resizeMode="cover" onLoad={onShown} /> : null}
      </ArrivalArt>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, veiled]}>
        {veils.map((layer) => (
          <PoolLayerView key={layer.slot} present={layer.present} motion="hero">
            <Veil color={layer.item} stops={tall ? TALL : WIDE} width={width} height={height} />
          </PoolLayerView>
        ))}
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  frame: { position: "absolute", top: 0, overflow: "hidden" },
  left: { left: 0 },
  right: { right: 0 },
  poster: { transform: [{ scale: POSTER_SCALE }], transformOrigin: "50% 30%" },
});
