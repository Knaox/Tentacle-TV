import { memo, useCallback, useEffect, useRef } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { PREVIEW_ZONE_FADE } from "@tentacle-tv/tv-core";
import { SoftGradient } from "../background/SoftGradient";
import { useCalm } from "../motion/calm";
import { motionTo } from "../motion/motion";
import { useStill } from "../motion/stillness";
import { alpha } from "../skin/skin";
import { SCENE_DRIFT } from "./sceneMotion";
import { SCENE } from "./sceneLayout";
import { useScene } from "./SceneProvider";
import type { SceneItem, SceneLayerIndex } from "./useSceneLayers";
import { useSceneWatch } from "./useSceneWatch";

/**
 * L'IMAGE de la scène, plein cadre, et son SEUL voile (artefact « Mue TV »,
 * `.art`) : un dégradé de la couleur de la page depuis la gauche, un autre
 * depuis le bas, où l'image se fond dans la page. Elle défile avec la scène ;
 * ses deux calques changent en un seul fondu (`useSceneLayers`), la couleur
 * de la page avec eux. À l'arrivée sur la page, la couleur et le texte sont là
 * d'abord ; l'image, elle, fond dès qu'elle est chargée.
 *
 * Pendant la bande-annonce, l'image seule s'efface : la vidéo, posée derrière
 * la page au même endroit, se voit à travers le même voile.
 *
 * Apple TV : l'image dérive lentement, puis se pose (`SCENE_DRIFT`) — une
 * transformation, une fois par titre, jamais en boucle.
 */
export const SceneArtwork = memo(function SceneArtwork() {
  const scene = useScene();
  const { watch, stage } = useSceneWatch();
  if (!scene) return null;
  return (
    <View pointerEvents="none" style={styles.art}>
      {scene.order.map((layer) => {
        const item = scene.items[layer];
        return item ? (
          <Layer key={layer} layer={layer} item={item} opacity={scene.opacities[layer]} watch={watch} stage={stage} posed={scene.incoming !== layer} onSettled={scene.onSettled} />
        ) : null;
      })}
    </View>
  );
});

const Layer = memo(function Layer({ layer, item, opacity, watch, stage, posed, onSettled }: {
  layer: SceneLayerIndex;
  item: SceneItem;
  opacity: SharedValue<number>;
  watch: SharedValue<number>;
  stage: SharedValue<number>;
  /** Le calque ne fond pas lui-même : à son montage, son image fond seule. */
  posed: boolean;
  onSettled: (layer: SceneLayerIndex, key: string) => void;
}) {
  const reduced = useCalm();
  // Sous l'ouverture du démarrage, l'image est posée sans fondu ; elle ne dérive qu'une fois vue.
  const still = useStill();
  const { key, uri, colors } = item;
  const drift = useSharedValue(1);
  const arrival = useSharedValue(posed ? 0 : 1);
  const arriving = useRef(posed);
  const settled = useCallback(() => {
    if (arriving.current) arrival.value = motionTo(1, PREVIEW_ZONE_FADE.backdropMs, reduced || still);
    arriving.current = false;
    onSettled(layer, key);
  }, [arrival, reduced, still, onSettled, layer, key]);
  useEffect(() => {
    if (!SCENE_DRIFT || reduced) return;
    drift.value = 0;
    if (still) return;
    drift.value = withTiming(1, { duration: SCENE_DRIFT.ms, easing: Easing.bezier(...SCENE_DRIFT.curve) });
  }, [key, drift, reduced, still]);
  const fade = useAnimatedStyle(() => ({ opacity: opacity.value }));
  const face = useAnimatedStyle(() => ({ opacity: arrival.value * (1 - watch.value * stage.value) }));
  const move = useAnimatedStyle(() => {
    const away = 1 - drift.value;
    return { transform: [{ translateX: away * SCENE.width * 0.014 }, { scale: 1 + away * 0.09 }] };
  });
  return (
    <Animated.View style={[StyleSheet.absoluteFill, fade]}>
      {uri ? (
        <Animated.View style={[StyleSheet.absoluteFill, styles.clip, face]}>
          <Animated.View style={[StyleSheet.absoluteFill, SCENE_DRIFT ? move : null]}>
            <Image key={key} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onLoad={settled} onError={settled} />
          </Animated.View>
        </Animated.View>
      ) : null}
      <SceneVeil bg={colors.bg} />
    </Animated.View>
  );
});

/** Le voile de l'artefact (`.art::after`), dans la couleur de la page. */
export const SceneVeil = memo(function SceneVeil({ bg }: { bg: string }) {
  return (
    <>
      <SoftGradient
        width={SCENE.width}
        height={SCENE.height}
        colors={[alpha(bg, 0.92), alpha(bg, 0.7), alpha(bg, 0)]}
        locations={[0, 0.3, 0.66]}
        start={LEFT}
        end={RIGHT}
      />
      <SoftGradient
        width={SCENE.width}
        height={SCENE.height}
        colors={[alpha(bg, 0), alpha(bg, 0.2), alpha(bg, 0.82), bg]}
        locations={[0.34, 0.48, 0.76, 0.97]}
      />
    </>
  );
});

const LEFT = { x: 0, y: 0.5 };
const RIGHT = { x: 1, y: 0.5 };

const styles = StyleSheet.create({
  art: { position: "absolute", left: 0, top: 0, width: SCENE.width, height: SCENE.height },
  clip: { overflow: "hidden" },
});
