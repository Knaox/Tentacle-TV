import { memo, useEffect, useMemo, useRef, type ReactNode } from "react";
import { StyleSheet, UIManager, View, requireNativeComponent, type HostComponent, type ViewProps } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import { previewZoneWatchingMs, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { useStageShown, useStageSurface } from "../cards/trailerPreviewPort";
import { motionTo } from "../motion/motion";
import { skinOfPalette } from "../skin/artworkSkin";
import { SkinProvider, useSkinColors } from "../skin/SkinProvider";
import { OpenFlap } from "./OpenFlap";
import { flapIn } from "./openMotion";
import { OpenPoster } from "./OpenPoster";
import { TrailerCaption } from "./TrailerCaption";

/**
 * Le dessin d'une carte OUVERTE, sur Android TV — celui d'`OpenVisual` : son
 * affiche à gauche, à sa place, le rabat à sa droite dans la couleur du film,
 * et, pendant la bande-annonce, le titre seul sur la vidéo posée derrière la page.
 *
 * Son bord droit s'écarte avec l'ouverture : c'est le contour d'une vue native
 * (`TentacleOpenClip`), que la piste pousse (`OpenRowMotion`) en même temps que
 * les cartes suivantes et le cadre blanc.
 */
interface ClipProps extends ViewProps {
  cornerRadius?: number;
  posterWidth?: number;
  children?: ReactNode;
}
const CLIP_NAME = "TentacleOpenClip";
const NativeClip: HostComponent<ClipProps> | null = UIManager.getViewManagerConfig(CLIP_NAME) != null ? requireNativeComponent<ClipProps>(CLIP_NAME) : null;
/** La vue que la piste native élargit (`OpenRowMotion.CLIP_ID`). */
const CLIP_ID = "open:clip";

export const SlotVisual = memo(function SlotVisual({ card, metrics }: { card: CardModel; metrics: OpenCardMetrics }) {
  const { openWidth: width, height, posterWidth, openRadius: radius } = metrics;
  const reduced = useReducedMotion();
  const skin = useMemo(() => skinOfPalette(card.palette), [card.palette]);
  const { bg2 } = useSkinColors(skin);
  // Montée pour s'ouvrir : le rabat paraît juste après le départ.
  const reveal = useSharedValue(0);
  useEffect(() => {
    reveal.value = flapIn(reduced);
  }, [reveal, reduced]);
  const { watch, seen } = useWatched(card.id, reduced);
  // La face ne s'efface que là où la scène montre sa vidéo : la scène coupée, elle revient à la même image.
  const stage = useStageShown(1);
  const face = useAnimatedStyle(() => ({ opacity: 1 - watch.value * stage.value }));
  const watched = useAnimatedStyle(() => ({ opacity: watch.value * stage.value }));
  const flap = useAnimatedStyle(() => ({ opacity: reveal.value }));
  const Clip = NativeClip ?? View;
  return (
    <SkinProvider skin={skin}>
      <Animated.View style={[StyleSheet.absoluteFill, face]}>
        <Clip nativeID={CLIP_ID} collapsable={false} cornerRadius={radius} posterWidth={posterWidth} style={[StyleSheet.absoluteFill, { backgroundColor: bg2 }]}>
          <View style={[styles.poster, { width: posterWidth, height }]}>
            <OpenPoster card={card} width={posterWidth} height={height} focused />
          </View>
          <Animated.View needsOffscreenAlphaCompositing={false} style={[styles.flap, { left: posterWidth }, flap]}>
            <OpenFlap card={card} width={width - posterWidth} height={height} />
          </Animated.View>
        </Clip>
      </Animated.View>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, watched]}>
        {seen ? <TrailerCaption title={card.title} width={width} radius={radius} /> : null}
      </Animated.View>
    </SkinProvider>
  );
});

/** 0 → 1 : la bande-annonce de ce titre se montre derrière la page. Quittée pendant sa vidéo, la carte reprend
 *  son image d'un coup, à l'image même où la scène se coupe. `seen` : elle s'est montrée — ce qui se pose sur la
 *  vidéo n'existe qu'à partir de là, la plupart des cartes ouvertes n'y arrivent jamais. */
function useWatched(cardId: string, reduced: boolean) {
  const watch = useSharedValue(0);
  const surface = useStageSurface(cardId);
  const seen = useRef(false);
  if (surface === "watching") seen.current = true;
  useEffect(() => {
    const watching = surface === "watching";
    watch.value = motionTo(watching ? 1 : 0, previewZoneWatchingMs(watching, surface !== "away"), reduced);
  }, [surface, watch, reduced]);
  return { watch, seen: seen.current };
}

const styles = StyleSheet.create({
  poster: { position: "absolute", left: 0, top: 0, overflow: "hidden" },
  flap: { position: "absolute", top: 0 },
});
