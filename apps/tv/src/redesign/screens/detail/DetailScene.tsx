import { memo, useCallback, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { SoftGradient } from "../../background/SoftGradient";
import { SCENE_DRIFT, SCENE_PARALLAX } from "../../hero/sceneMotion";
import { driftAt } from "../../motion/arrivalCurves";
import { ArrivalArt, useArrival, useVeilArrival } from "../../motion/ArrivalPage";
import { useCalm } from "../../motion/calm";
import { motionTo } from "../../motion/motion";
import { useStill } from "../../motion/stillness";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { SCENE_HEIGHT } from "./detailLayout";

/**
 * L'IMAGE d'une fiche, bord à bord, et son seul voile (artefact « Mue TV »,
 * `.art`) : le fond du titre en 16:9 ; sans fond, son affiche calée à droite,
 * agrandie, ses bords blancs sortis du cadre. Le voile est la couleur de la
 * page : plein au pied et à gauche, là où le texte se lit.
 *
 * Elle vit DANS la page et s'en va avec le premier écran : sur Apple TV elle
 * part moins vite que lui (`SCENE_PARALLAX`), et s'éteint avant que le contenu
 * ne la recouvre. Aucun de ses fondus ne demande de surface hors écran
 * (`needsOffscreenAlphaCompositing`).
 *
 * Son mouvement (Apple TV) : elle s'envole de la carte d'où l'on vient
 * (`ArrivalPage`) — sans carte, elle fond une fois chargée — et dérive
 * lentement jusqu'à se poser, une fois, jamais en boucle.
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
/**
 * L'affiche (`.art.pos img`) : large de 900 dans un cadre de 900 × 926, calée à
 * 12 % du haut, puis agrandie de 1,16 depuis 50 % 30 % ; ses bords, à gauche et
 * en bas, restent hors du cadre.
 */
const POSTER = { frame: 900, clipLeft: 7, clip: 0.996, left: -72, width: 1044, ratio: 1.5 } as const;
/** Sa hauteur et son haut, d'après sa hauteur pour une largeur de 1 (`ratio`) : une affiche n'est pas toujours en 2:3. */
const posterBox = (ratio: number) => ({ top: 84.5 - 125.3 * ratio, height: POSTER.width * ratio });
const FROM_LEFT = { start: { x: 0, y: 0.5 }, end: { x: 1, y: 0.5 } } as const;
/** Éteinte à mi-chemin de la première section. */
const GONE_AT = 520;

/** La place de l'image à l'écran, celle où se pose l'image en vol (`ArrivalPage`, `art`). */
export function detailArtBox(tall: boolean, height: number) {
  return tall
    ? { x: WIDTH - POSTER.frame, y: 0, width: POSTER.frame, height: height - FOOT }
    : { x: 0, y: 0, width: WIDTH, height: height - FOOT };
}

/** L'affiche dans ce cadre, qu'elle déborde. */
export const DETAIL_POSTER_PLACE = { left: POSTER.left, right: undefined, bottom: undefined, width: POSTER.width, ...posterBox(POSTER.ratio) } as const;

/** Les deux dégradés du voile : le pied, et le côté du texte — ce côté est à gauche, d'où l'affiche se fond aussi. */
const SHADES = {
  wide: { foot: [[0, 0.34], [0.2, 0.48], [0.82, 0.76], [1, 0.97]], side: [[0.92, 0], [0.7, 0.3], [0, 0.66]] },
  tall: { foot: [[0, 0.56], [1, 0.98]], side: [[1, 0], [0.5, 0.38], [0, 0.74]] },
  // Une scène tassée (hors de l'artefact) : le titre et le résumé y montent jusqu'en haut de l'image, le voile les suit.
  short: { foot: [[0, 0.3], [0.2, 0.48], [0.82, 0.76], [1, 0.97]], side: [[0.92, 0], [0.76, 0.36], [0.56, 0.62], [0, 0.86]] },
} as const;

/** Le voile de l'image, dans son cadre — posée, ou en vol (`ArrivalPage`, `veil`). */
export const DetailVeil = memo(function DetailVeil({ tall, height }: { tall: boolean; height: number }) {
  const { bg } = useSkin();
  const width = tall ? POSTER.frame : WIDTH;
  const { foot, side } = tall ? SHADES.tall : height < SCENE_HEIGHT ? SHADES.short : SHADES.wide;
  const shades = (stops: ReadonlyArray<readonly [number, number]>) => ({ colors: stops.map(([a]) => alpha(bg, a)), locations: stops.map(([, at]) => at) });
  return (
    <View pointerEvents="none" style={[styles.veil, { width, height }]}>
      <SoftGradient width={width} height={height} {...shades(side)} {...FROM_LEFT} />
      <SoftGradient width={width} height={height} {...shades(foot)} />
    </View>
  );
});

export const DetailScene = memo(function DetailScene({ uri, posterUri, height, scrollY }: DetailSceneProps) {
  const calm = useCalm();
  const covered = useStill();
  const { flight, away } = useArrival();
  const tall = !uri && !!posterUri;
  const drift = tall ? null : SCENE_DRIFT;
  const [ready, setReady] = useState(false);
  const [ratio, setRatio] = useState<number>(POSTER.ratio);
  const arrival = useSharedValue(0);
  const onLoad = useCallback((event: { nativeEvent: { source?: { width: number; height: number } } }) => {
    const { width: wide, height: high } = event.nativeEvent.source ?? { width: 0, height: 0 };
    if (tall && wide > 0 && high > 0) setRatio(high / wide);
    // Venue d'une carte, elle est déjà à l'écran : elle prend sa place d'un coup.
    arrival.value = motionTo(1, "imageIn", calm || covered || flight !== null);
    setReady(true);
  }, [arrival, calm, covered, flight, tall]);
  const veil = useVeilArrival();
  const veiled = useAnimatedStyle(() => ({ opacity: veil.value }));
  const follow = useAnimatedStyle(() => ({ transform: [{ translateY: Math.max(0, scrollY.value) * SCENE_PARALLAX }] }));
  const face = useAnimatedStyle(() => {
    const opacity = arrival.value * interpolate(scrollY.value, [0, GONE_AT], [1, 0], Extrapolation.CLAMP);
    return drift && away ? { opacity, transform: driftAt(away.value, drift, WIDTH) } : { opacity };
  });
  if (!uri && !posterUri) return null;
  const image = height - FOOT;
  const width = tall ? POSTER.frame : WIDTH;
  return (
    <Animated.View pointerEvents="none" style={[styles.art, tall ? styles.right : styles.left, { width, height }, SCENE_PARALLAX > 0 ? follow : null]}>
      <ArrivalArt ready={ready}>
        <View style={[styles.clip, tall ? { left: POSTER.clipLeft, right: 0, height: image * POSTER.clip } : { left: 0, right: 0, height: image }]}>
          {/* Le fondu est à une enveloppe SANS opacité de groupe : posé sur l'image, il demande une surface plein cadre, et une
              de plus à chaque taille quand la page recule sous un volet (22 en 0,4 s, mesuré le 30/12). */}
          <Animated.View needsOffscreenAlphaCompositing={false} style={[tall ? [styles.poster, posterBox(ratio)] : StyleSheet.absoluteFill, face]}>
            <Image source={{ uri: uri ?? posterUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
          </Animated.View>
        </View>
      </ArrivalArt>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, veiled]}>
        <DetailVeil tall={tall} height={height} />
      </Animated.View>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  // Rognée : l'image qui se pose est un peu plus grande que la scène.
  art: { position: "absolute", top: 0, overflow: "hidden" },
  left: { left: 0 },
  right: { right: 0 },
  // Droit, sans arrondi : un simple rognage, aucune passe.
  clip: { position: "absolute", top: 0, overflow: "hidden" },
  poster: { position: "absolute", left: POSTER.left - POSTER.clipLeft, width: POSTER.width },
  veil: { position: "absolute", left: 0, top: 0 },
});
