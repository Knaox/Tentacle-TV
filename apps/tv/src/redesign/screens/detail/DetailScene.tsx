import { memo, useCallback, useEffect } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { Easing, Extrapolation, interpolate, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { SoftGradient } from "../../background/SoftGradient";
import { SCENE_DRIFT, SCENE_PARALLAX } from "./sceneDrift";
import { motionTo } from "../../motion/motion";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";

/**
 * L'IMAGE d'une fiche, bord à bord, et son seul voile (artefact « Mue TV »,
 * `.art`) : le fond du titre en 16:9 ; sans fond, son affiche calée à droite,
 * agrandie, ses bords blancs sortis du cadre. Le voile est la couleur de la
 * page : plein au pied et à gauche, là où le texte se lit.
 *
 * Elle vit DANS la page et s'en va avec le premier écran : sur Apple TV elle
 * part moins vite que lui (`SCENE_PARALLAX`), et s'éteint avant que le contenu
 * ne la recouvre. Son opacité est la sienne, jamais celle d'un groupe : une
 * image seule se fond sans passe hors écran.
 *
 * Son mouvement : elle fond une fois chargée, puis dérive lentement et se pose
 * (`SCENE_DRIFT`, Apple TV) — une fois, jamais en boucle.
 */
export interface DetailSceneProps {
  uri?: string;
  posterUri?: string;
  height: number;
  scrollY: SharedValue<number>;
}

const WIDTH = 1920;
/** Quatre points de moins que la scène : son pied est sous le voile. */
const FOOT = 4;
/** L'affiche : son cadre à droite, et l'image dedans (900 × 1350, agrandie de 1,16 depuis 50 % 30 %, calée à 12 % du haut). */
const POSTER = { frame: 900, clipLeft: 7, clip: 0.996, left: -72, top: -104, width: 1044, height: 1566 } as const;
const FROM_LEFT = { start: { x: 0, y: 0.5 }, end: { x: 1, y: 0.5 } } as const;
/** Éteinte à mi-chemin de la première section. */
const GONE_AT = 520;

export const DetailScene = memo(function DetailScene({ uri, posterUri, height, scrollY }: DetailSceneProps) {
  const { bg } = useSkin();
  const reduced = useReducedMotion();
  const tall = !uri && !!posterUri;
  const still = tall || reduced || !SCENE_DRIFT;
  const arrival = useSharedValue(0);
  const drift = useSharedValue(still ? 1 : 0);
  useEffect(() => {
    if (still || !SCENE_DRIFT) return;
    drift.value = withTiming(1, { duration: SCENE_DRIFT.ms, easing: Easing.bezier(...SCENE_DRIFT.curve) });
  }, [still, drift]);
  const onLoad = useCallback(() => {
    arrival.value = motionTo(1, "imageIn", reduced);
  }, [arrival, reduced]);
  const follow = useAnimatedStyle(() => ({ transform: [{ translateY: Math.max(0, scrollY.value) * SCENE_PARALLAX }] }));
  const face = useAnimatedStyle(() => {
    const opacity = arrival.value * interpolate(scrollY.value, [0, GONE_AT], [1, 0], Extrapolation.CLAMP);
    if (!SCENE_DRIFT) return { opacity };
    const away = 1 - drift.value;
    return { opacity, transform: [{ translateX: away * WIDTH * SCENE_DRIFT.shift }, { scale: 1 + away * (SCENE_DRIFT.scale - 1) }] };
  });
  if (!uri && !posterUri) return null;
  const image = height - FOOT;
  const foot = tall ? [[0, 0.56], [1, 0.98]] : [[0, 0.34], [0.2, 0.48], [0.82, 0.76], [1, 0.97]];
  const side = tall ? [[1, 0], [0.5, 0.38], [0, 0.74]] : [[0.92, 0], [0.7, 0.3], [0, 0.66]];
  const width = tall ? POSTER.frame : WIDTH;
  const shades = (stops: number[][]) => ({ colors: stops.map(([a]) => alpha(bg, a)), locations: stops.map(([, at]) => at) });
  return (
    <Animated.View pointerEvents="none" style={[styles.art, tall ? styles.right : styles.left, { width, height }, SCENE_PARALLAX > 0 ? follow : null]}>
      <View style={[styles.clip, tall ? { left: POSTER.clipLeft, right: 0, height: image * POSTER.clip } : { left: 0, right: 0, height: image }]}>
        {tall ? (
          <Animated.View style={[styles.poster, face]}>
            <Image source={{ uri: posterUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
          </Animated.View>
        ) : (
          <Animated.Image source={{ uri }} style={[StyleSheet.absoluteFill, face]} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
        )}
      </View>
      <SoftGradient width={width} height={height} {...shades(side)} {...FROM_LEFT} />
      <SoftGradient width={width} height={height} {...shades(foot)} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  art: { position: "absolute", top: 0, overflow: "hidden" },
  left: { left: 0 },
  right: { right: 0 },
  // Droit, sans arrondi : un simple rognage, aucune passe.
  clip: { position: "absolute", top: 0, overflow: "hidden" },
  poster: { position: "absolute", left: POSTER.left - POSTER.clipLeft, top: POSTER.top, width: POSTER.width, height: POSTER.height },
});
