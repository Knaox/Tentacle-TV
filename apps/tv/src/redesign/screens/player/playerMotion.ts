import { useLayoutEffect } from "react";
import { Easing, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useCalm } from "../../motion/calm";
import { MOTION_ENABLED, motionTo } from "../../motion/motion";
import { springAt, springMs } from "../../motion/spring";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { RENDER } from "../../render/renderProfile";

/**
 * Ce qui arrive à l'écran du lecteur MONTE (Apple TV), comme le contenu d'une
 * page (`motion/rise`) : 34 points, sur le ressort des pages, un morceau après
 * l'autre — le titre, la barre, les durées, les commandes ; un encart du coin,
 * d'un bloc. Ailleurs, un fondu seul : un glissement ou un fondu, jamais les
 * deux.
 *
 * À la différence d'une page, l'habillage REVIENT sans se remonter : c'est
 * pourquoi il a son horloge. L'opacité se pose sur chaque MORCEAU, jamais sur
 * l'habillage entier : un groupe plein cadre à demi transparent se compose
 * hors écran, à la taille de la dalle. Et aucun morceau n'en demande une
 * (`needsOffscreenAlphaCompositing={false}`) : une vidéo 4K HDR occupe déjà le
 * rendu dessous.
 */

const RISES = RENDER.travel && MOTION_ENABLED;
const RISE = 34;
const STEP_MS = 42;
const ROWS = 4;
/** Ce que l'habillage descend en s'effaçant à l'inactivité. */
const SINK = 26;
const { response, dampingFraction } = TV_MOTION.spring.page;
const END_MS = (ROWS - 1) * STEP_MS + springMs(TV_MOTION.spring.page);

/** L'horloge d'une montée : des millisecondes, jusqu'au dernier morceau posé. */
const riseClock = () => withTiming(END_MS, { duration: END_MS, easing: Easing.linear });

export interface ChromeMotion {
  /** L'habillage est là : 1 entier, 0 parti. */
  fade: SharedValue<number>;
  /** Où en est la montée, en millisecondes. */
  clock: SharedValue<number>;
  /** Ce qu'il descend en partant : 1 à l'inactivité, 0 quand une copie prend sa place. */
  sinks: SharedValue<number>;
}

/**
 * L'arrivée et le départ de l'habillage. `relayed` : sa copie inerte est déjà
 * dessous (`OsdStill` — un volet, l'avance) : il paraît et s'efface alors SUR
 * PLACE, sur le relais `handoff`, dont la somme ne retombe jamais sous le
 * plein.
 */
export function useChromeMotion(shown: boolean, relayed: boolean): ChromeMotion {
  const reduced = useCalm();
  const fade = useSharedValue(shown ? 1 : 0);
  const clock = useSharedValue(END_MS);
  const sinks = useSharedValue(1);
  useLayoutEffect(() => {
    if (!shown) {
      sinks.value = relayed || !RISES ? 0 : 1;
      fade.value = motionTo(0, relayed ? "handoff" : "chrome", reduced);
      return;
    }
    if (relayed || !RISES || reduced) {
      clock.value = END_MS;
      fade.value = motionTo(1, relayed ? "handoff" : "chrome", reduced);
      return;
    }
    fade.value = 1;
    clock.value = 0;
    clock.value = riseClock();
    // `relayed` se lit au moment du geste : il ne relance rien.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shown, reduced]);
  return { fade, clock, sinks };
}

/** Un morceau de l'habillage, de rang `rank`. */
export function useChromeRow({ fade, clock, sinks }: ChromeMotion, rank: number) {
  return useAnimatedStyle(() => {
    const at = springAt(clock.value - rank * STEP_MS, response, dampingFraction);
    return {
      // Jamais tout à fait 0 : tvOS tiendrait pour caché le bouton qui y attend le focus.
      opacity: Math.max(SWAP_FLOOR, at * fade.value),
      transform: [{ translateY: RISE * (1 - at) + SINK * sinks.value * (1 - fade.value) }],
    };
  });
}

/** L'arrivée d'un encart du coin, à son montage : il monte (Apple TV), ou fond. */
export function useCornerArrival() {
  const reduced = useCalm();
  const still = reduced || !MOTION_ENABLED;
  // Apple TV : l'horloge de la montée ; ailleurs, un fondu de 0 à 1.
  const p = useSharedValue(still ? (RISES ? END_MS : 1) : 0);
  useLayoutEffect(() => {
    if (!still) p.value = RISES ? riseClock() : motionTo(1, "chrome");
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return useAnimatedStyle(() => {
    const at = RISES ? springAt(p.value, response, dampingFraction) : p.value;
    return { opacity: Math.max(SWAP_FLOOR, at), transform: [{ translateY: RISES ? RISE * (1 - at) : 0 }] };
  });
}
