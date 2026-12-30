import { createContext, memo, useCallback, useContext, useEffect, useLayoutEffect, useMemo, useState, type ReactNode } from "react";
import { Image, StyleSheet, View, type ImageStyle } from "react-native";
import Animated, { Easing, runOnJS, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { artMark, flightPose, type FlightBox } from "@tentacle-tv/tv-core";
import type { SceneDrift as DriftPace } from "../hero/sceneLayout";
import { holdHome, takeOff, type Flight } from "./flight";
import { useCalm } from "./calm";
import { MOTION_ENABLED } from "./motion";
import { springAt, springMs } from "./spring";
import { useStill } from "./stillness";
import { RENDER } from "../render/renderProfile";

/**
 * LA RACINE d'une page qu'on ouvre (une fiche, une personne, une saga) : son
 * fond, et l'image qui s'envole de la carte d'où l'on vient. Apple TV ; ailleurs
 * ou sans départ (`FocusTarget`, prop `flight`), un simple fond, et la page
 * arrive dans le fondu de la pile.
 *
 *   <ArrivalPage ground={skin.bg} imageUri={backdropUri} art={{ height: 956 }}>
 *     <PageBody pushed={nav.expanded}>
 *       <ArrivalArt ready={loaded}>{…l'image, sans son voile…}</ArrivalArt>
 *       …
 *     </PageBody>
 *     <NavRail {...nav} />
 *   </ArrivalPage>
 *
 * - L'image de la carte est déjà là : elle part aussitôt, sans attendre la
 *   fiche ; celle de la page (`imageUri`) paraît dessus dès qu'elle est
 *   chargée, dans le même mouvement. Posée, elle cède la place à l'image de la
 *   page (`ArrivalArt`, que `SceneArt` porte déjà).
 * - La page d'avant reste dessous le temps que le fond se ferme : la pile
 *   native la garde en place (repère `page:hold`, `TentaclePageFlight.m`).
 * - `drift` : la dérive lente de l'image (`hero/sceneMotion`). Une seule horloge
 *   pour toute la page (`useArrival().away`) : l'image en vol et celle de la
 *   page sont au même point quand l'une cède la place à l'autre.
 * - `veil` : le voile de l'image, à la taille d'`art`. Il vole AVEC elle, collé
 *   à son cadre, et s'épaissit en route ; la page garde le sien (`useVeilArrival`)
 *   éteint jusque-là. L'image posée et son voile paraissent dans la même image
 *   d'écran : une seule valeur les tient (`shown`).
 * - AU RETOUR, tout est natif : l'image d'`ArrivalArt` (repère `page:art:…`)
 *   rentre dans la carte pendant que la page d'avant est déjà là.
 *
 * Que des transformations d'une vue de taille fixe : le cadre qui coupe et
 * l'image se compensent (deux échelles inverses). Aucun arrondi en vol : une
 * découpe arrondie dont la taille change a fait tomber le rendu de l'Apple TV.
 */

/** La dérive d'une image : son rythme, et d'où elle part — plus grande, décalée d'une part de sa largeur. */
interface SceneDrift extends DriftPace {
  scale: number;
  shift: number;
}

export interface ArrivalState {
  /** La page vient d'une carte : son image vole, puis se pose. */
  flight: Flight | null;
  /** La carte où l'image rentrera quand on quittera la page ; nulle : la page s'en va en s'effaçant. */
  home: FlightBox | null;
  /** L'image est posée (ou il n'y avait pas d'envol) : la page montre la sienne. */
  landed: boolean;
  /** La page a son image à l'écran : celle qui a volé peut s'en aller. */
  onArtReady: () => void;
  /** Ce qu'il reste de la dérive : 1 au départ, 0 posée. Nul : la page n'en a pas. */
  away: SharedValue<number> | null;
  /** L'image de la page est là (1), ou celle de la carte vole encore (0). */
  shown: SharedValue<number> | null;
  /** Le voile vole avec l'image : celui de la page attend `shown`. */
  veiled: boolean;
}

const HERE: ArrivalState = { flight: null, home: null, landed: true, onArtReady: () => undefined, away: null, shown: null, veiled: false };
const ArrivalContext = createContext<ArrivalState>(HERE);

export const useArrival = (): ArrivalState => useContext(ArrivalContext);

/** Ce qu'attend le premier morceau d'une page qui arrive (`RiseGroup delayMs`) : l'image d'abord. */
export function useRiseDelay(): number {
  return useArrival().flight ? 190 : 60;
}

/** Le fond se ferme sur la page d'avant. */
const GROUND_MS = 340;
const FLY = TV_MOTION.spring.fly;
const FLY_MS = springMs(FLY);
/** Le même ressort, en courbe d'une durée quelconque. */
const flyEase = (t: number) => {
  "worklet";
  return springAt(t * FLY_MS, FLY.response, FLY.dampingFraction);
};
/** La page n'a jamais montré d'image (une erreur) : celle de la carte s'efface quand même. */
const FORGET_MS = 4000;

const SCREEN: FlightBox = { x: 0, y: 0, width: 1920, height: 1080 };

export function ArrivalPage({ ground, imageUri, art, imagePlace, drift = null, veil, children }: {
  ground: string;
  /** L'image de la page, à l'adresse exacte où elle la demande : elle paraît en vol dès qu'elle est chargée. */
  imageUri?: string | null;
  /** La place de cette image ; tout l'écran par défaut. */
  art?: Partial<FlightBox>;
  /** La place de l'image DANS ce cadre, quand elle le déborde (une affiche agrandie) ; il la coupe. */
  imagePlace?: ImageStyle;
  /** La dérive de l'image, jouée une fois. */
  drift?: SceneDrift | null;
  /** Le voile de l'image, qui vole avec elle. */
  veil?: ReactNode;
  children: ReactNode;
}) {
  const calm = useCalm();
  const away = useDrift(drift, calm);
  const [{ flight, home }] = useState(() => (calm ? { flight: null, home: null } : takeOff()));
  useEffect(() => holdHome(home), [home]);
  const [landed, setLanded] = useState(flight === null);
  const [gone, setGone] = useState(flight === null);
  const shown = useSharedValue(flight ? 0 : 1);
  const veiled = !!veil;
  const onLanded = useCallback(() => setLanded(true), []);
  const onArtReady = useCallback(() => {
    shown.value = 1;
    setGone(true);
  }, [shown]);
  const state = useMemo<ArrivalState>(
    () => (flight || home || drift ? { flight, home, landed, onArtReady, away: drift ? away : null, shown, veiled } : HERE),
    [flight, home, landed, onArtReady, drift, away, shown, veiled],
  );
  useEffect(() => {
    if (!landed || gone) return undefined;
    const timer = setTimeout(onArtReady, FORGET_MS);
    return () => clearTimeout(timer);
  }, [landed, gone, onArtReady]);
  return (
    <View nativeID={flight ? "page:hold" : "page"} style={[styles.page, flight && !landed ? null : { backgroundColor: ground }]}>
      {flight && !landed ? <Ground color={ground} /> : null}
      {flight && !gone ? <Flying flight={flight} imageUri={imageUri} art={{ ...SCREEN, ...art }} imagePlace={imagePlace} drift={drift} away={away} veil={veil} onLanded={onLanded} /> : null}
      <ArrivalContext.Provider value={state}>{children}</ArrivalContext.Provider>
    </View>
  );
}

/** La dérive part à l'arrivée de la page, ou une fois l'ouverture du démarrage passée. */
function useDrift(drift: SceneDrift | null, reduced: boolean): SharedValue<number> {
  const calm = useStill();
  const still = drift === null || reduced;
  const away = useSharedValue(still ? 0 : 1);
  useEffect(() => {
    if (!drift || still || calm) return;
    away.value = withTiming(0, { duration: drift.ms, easing: Easing.bezier(...drift.curve) });
  }, [away, drift, still, calm]);
  return away;
}

/** Où la dérive en est, pour une image de cette largeur. */
export function driftAt(away: number, drift: SceneDrift, width: number) {
  "worklet";
  return [{ translateX: away * width * drift.shift }, { scale: 1 + away * (drift.scale - 1) }];
}

/** Sans envol, l'image d'une page qui arrive recule lentement à sa place. */
const SETTLE = { from: 1.07, ms: 1100 } as const;

/**
 * L'IMAGE d'une page (sans son voile) : cachée tant que celle de la carte vole,
 * puis à sa place, au même point ; sans envol, elle se pose en reculant un peu.
 * `ready` : elle est chargée. Elle porte le repère du retour.
 */
export const ArrivalArt = memo(function ArrivalArt({ ready = true, children }: { ready?: boolean; children: ReactNode }) {
  const { flight, home, landed, onArtReady, shown } = useArrival();
  const covered = useStill();
  const still = useCalm() || covered || !MOTION_ENABLED || !RENDER.travel || flight !== null;
  const settled = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (!still) settled.value = withTiming(1, { duration: SETTLE.ms, easing: flyEase });
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const settle = useAnimatedStyle(() => ({ transform: [{ scale: SETTLE.from + (1 - SETTLE.from) * settled.value }] }));
  // Venue d'une carte, elle paraît d'un coup, avec son voile : la même valeur, donc la même image d'écran.
  const appear = useAnimatedStyle(() => ({ opacity: shown ? shown.value : 1 }));
  useEffect(() => {
    if (!flight || !landed || !ready) return undefined;
    if (shown) shown.value = 1;
    // Une image de plus : la sienne est alors dessinée par-dessus celle qui s'en va.
    const frame = requestAnimationFrame(onArtReady);
    return () => cancelAnimationFrame(frame);
  }, [flight, landed, ready, shown, onArtReady]);
  return (
    <Animated.View pointerEvents="none" nativeID={home ? artMark(home) : undefined} style={[StyleSheet.absoluteFill, flight ? appear : null, still ? null : settle]}>
      {children}
    </Animated.View>
  );
});

/** Le voile s'épaissit pendant le vol. */
const thicken = () => withTiming(1, { duration: 520, easing: Easing.bezier(0, 0, 0.58, 1) });

/** Le voile POSÉ d'une page, 0 → 1 : là d'emblée ; venue d'une carte, il paraît pendant le vol — ou, s'il vole avec l'image (`ArrivalPage veil`), en même temps qu'elle. */
export function useVeilArrival(): SharedValue<number> {
  const { flight, shown, veiled } = useArrival();
  const veil = useSharedValue(flight ? 0 : 1);
  useLayoutEffect(() => {
    if (flight && !veiled) veil.value = thicken();
  }, [flight, veiled, veil]);
  return veiled && shown ? shown : veil;
}

/** Le fond de la page, qui se ferme par-dessus celle d'avant. */
function Ground({ color }: { color: string }) {
  const shut = useSharedValue(0);
  useLayoutEffect(() => {
    shut.value = withTiming(1, { duration: GROUND_MS, easing: Easing.in(Easing.quad) });
  }, [shut]);
  const style = useAnimatedStyle(() => ({ opacity: shut.value }));
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: color }, style]} />;
}

const Flying = memo(function Flying({ flight, imageUri, art, imagePlace, drift, away, veil, onLanded }: {
  flight: Flight;
  imageUri?: string | null;
  art: FlightBox;
  imagePlace?: ImageStyle;
  drift: SceneDrift | null;
  away: SharedValue<number>;
  veil?: ReactNode;
  onLanded: () => void;
}) {
  const at = useSharedValue(0);
  // Le départ et l'arrivée sont ceux du décollage : rien ne les change en vol.
  const [{ pose, place }] = useState(() => ({ pose: flightPose(flight, art), place: art }));
  useLayoutEffect(() => {
    at.value = withTiming(FLY_MS, { duration: FLY_MS, easing: Easing.linear }, (finished) => {
      "worklet";
      if (finished) runOnJS(onLanded)();
    });
  }, [at, onLanded]);
  const { width, height } = place;
  // Le cadre qui coupe, à la taille de ce qu'on voit…
  const frame = useAnimatedStyle(() => {
    const p = springAt(at.value, FLY.response, FLY.dampingFraction);
    const scale = pose.scale + (1 - pose.scale) * p;
    const [cx, cy] = [(scale * (width - 2 * pose.cutX * (1 - p))) / width, (scale * (height - 2 * pose.cutY * (1 - p))) / height];
    return { transform: [{ translateX: pose.dx * (1 - p) }, { translateY: pose.dy * (1 - p) }, { scaleX: cx }, { scaleY: cy }] };
  });
  // …et l'image, qui défait son étirement : elle ne garde que l'agrandissement.
  const inside = useAnimatedStyle(() => {
    const p = springAt(at.value, FLY.response, FLY.dampingFraction);
    return { transform: [{ scaleX: width / (width - 2 * pose.cutX * (1 - p)) }, { scaleY: height / (height - 2 * pose.cutY * (1 - p)) }] };
  });
  // La dérive est celle de l'image seule : son voile ne dérive pas.
  const drifting = useAnimatedStyle(() => ({ transform: drift ? driftAt(away.value, drift, width) : [] }));
  const shade = useSharedValue(0);
  useLayoutEffect(() => {
    shade.value = thicken();
  }, [shade]);
  const shaded = useAnimatedStyle(() => ({ opacity: shade.value }));
  return (
    <Animated.View pointerEvents="none" style={[styles.flying, { left: place.x, top: place.y, width, height }, frame]}>
      <Animated.View style={[StyleSheet.absoluteFill, inside]}>
        <Animated.View style={[StyleSheet.absoluteFill, drifting]}>
          <Image source={{ uri: flight.uri }} style={[StyleSheet.absoluteFill, imagePlace]} resizeMode="cover" fadeDuration={0} />
          {imageUri && imageUri !== flight.uri ? <Over uri={imageUri} place={imagePlace} /> : null}
        </Animated.View>
        {veil ? <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, shaded]}>{veil}</Animated.View> : null}
      </Animated.View>
    </Animated.View>
  );
});

/** L'image de la page, sur celle de la carte : en fondu, une fois chargée. */
function Over({ uri, place }: { uri: string; place?: ImageStyle }) {
  const shown = useSharedValue(0);
  const style = useAnimatedStyle(() => ({ opacity: shown.value }));
  const onLoad = useCallback(() => {
    shown.value = withTiming(1, { duration: 120, easing: Easing.out(Easing.quad) });
  }, [shown]);
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, style]}>
      <Image source={{ uri }} style={[StyleSheet.absoluteFill, place]} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1 },
  flying: { position: "absolute", overflow: "hidden" },
});
