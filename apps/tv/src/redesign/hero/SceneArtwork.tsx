import { memo, useCallback, useEffect, useRef } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { PREVIEW_ZONE_FADE } from "@tentacle-tv/tv-core";
import { useCalm } from "../motion/calm";
import { motionTo } from "../motion/motion";
import { useCoveredArrival, useStill } from "../motion/stillness";
import { useSectionPassed } from "../openRow/pageSections";
import { SCENE } from "./sceneLayout";
import { SCENE_DRIFT, SCENE_PARALLAX } from "./sceneMotion";
import { useScene } from "./SceneProvider";
import { SceneVeil } from "./SceneVeil";
import type { SceneItem, SceneLayerIndex } from "./useSceneLayers";

/**
 * L'IMAGE de la scène, plein cadre, et son SEUL voile (artefact « Mue TV »,
 * `.art`). À l'arrivée sur la page, la couleur et le texte sont là d'abord ;
 * l'image fond dès qu'elle est chargée. D'un titre à l'autre, un fondu
 * (`useSceneLayers`), la couleur de la page avec lui.
 *
 * Jamais une opacité posée sur un GROUPE plein cadre : tvOS le composerait à
 * part, hors écran, à la taille de l'écran entier (le budget de rendu du
 * 30/12). Chaque image, chaque bande du voile porte la sienne ; un calque seul
 * se fond sans passe de plus.
 *
 * Apple TV : l'image dérive lentement, puis se pose (`SCENE_DRIFT`) — une fois
 * par titre, jamais en boucle. Le focus descendu aux rangées, elle part moins
 * vite que la page et s'efface avec la scène.
 */
export const SceneArtwork = memo(function SceneArtwork({ rank }: { rank: number }) {
  const scene = useScene();
  const passed = useSectionPassed(rank);
  const sunk = useSectionPassed(rank, true);
  const slide = useAnimatedStyle(() => ({ transform: [{ translateY: SCENE.travel * SCENE_PARALLAX * sunk.value }] }));
  if (!scene) return null;
  const [under, over] = scene.order;
  const crossing = scene.incoming !== null;
  return (
    <Animated.View pointerEvents="none" style={[styles.art, SCENE_PARALLAX > 0 ? slide : null]}>
      <View style={styles.clip}>
        {scene.order.map((layer) => {
          const item = scene.items[layer];
          // Un titre sans image arrive : l'ancienne se retire au lieu d'être recouverte.
          const leaving = crossing && layer === under && !scene.items[over]?.uri ? scene.opacities[over] : null;
          return item?.uri ? (
            <SceneImage key={`${layer}|${item.key}`} layer={layer} item={item} opacity={scene.opacities[layer]} leaving={leaving} passed={passed} posed={scene.incoming !== layer} onSettled={scene.onSettled} />
          ) : null;
        })}
      </View>
      {scene.order.map((layer) => {
        const item = scene.items[layer];
        return item ? <SceneVeil key={layer} bg={item.colors.bg} opacity={scene.opacities[layer]} leaving={crossing && layer === under ? scene.opacities[over] : null} passed={passed} /> : null;
      })}
    </Animated.View>
  );
});

const SceneImage = memo(function SceneImage({ layer, item, opacity, leaving, passed, posed, onSettled }: {
  layer: SceneLayerIndex;
  item: SceneItem;
  opacity: SharedValue<number>;
  leaving: SharedValue<number> | null;
  passed: SharedValue<number>;
  /** Le calque ne fond pas lui-même : à son montage, son image fond seule. */
  posed: boolean;
  onSettled: (layer: SceneLayerIndex, key: string) => void;
}) {
  const reduced = useCalm();
  // Sous l'ouverture du démarrage, l'image est posée : ni fondu, ni dérive, qui partirait sur une page déjà découverte.
  const still = useStill();
  const covered = useCoveredArrival();
  const { key, uri } = item;
  const drift = useSharedValue(SCENE_DRIFT && !reduced && !covered ? 0 : 1);
  const arrival = useSharedValue(posed ? 0 : 1);
  const arriving = useRef(posed);
  const settled = useCallback(() => {
    if (arriving.current) arrival.value = motionTo(1, PREVIEW_ZONE_FADE.backdropMs, reduced || still);
    arriving.current = false;
    onSettled(layer, key);
  }, [arrival, reduced, still, onSettled, layer, key]);
  useEffect(() => {
    if (!SCENE_DRIFT || reduced || covered) return;
    drift.value = withTiming(1, { duration: SCENE_DRIFT.ms, easing: Easing.bezier(...SCENE_DRIFT.curve) });
  }, [drift, reduced, covered]);
  const face = useAnimatedStyle(() => {
    const shown = opacity.value * arrival.value * (1 - passed.value) * (leaving ? 1 - leaving.value : 1);
    if (!SCENE_DRIFT) return { opacity: shown };
    const away = 1 - drift.value;
    return { opacity: shown, transform: [{ translateX: away * SCENE.width * SCENE_DRIFT.shift }, { scale: 1 + away * (SCENE_DRIFT.scale - 1) }] };
  });
  // L'opacité est à une vue qui ne compose pas de groupe : portée par l'image, React Native en
  // ferait une passe hors écran de la taille de la dalle, à chaque fondu.
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} style={[styles.image, face]}>
      <Image source={{ uri: uri ?? undefined }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onLoad={settled} onError={settled} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  art: { position: "absolute", left: 0, top: 0, width: SCENE.width, height: SCENE.height },
  // Droit, sans arrondi : un simple rognage, aucune passe.
  clip: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
  image: { position: "absolute", left: 0, top: 0, width: SCENE.width, height: SCENE.imageHeight },
});
