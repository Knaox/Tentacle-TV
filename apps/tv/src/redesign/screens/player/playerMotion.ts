import { useLayoutEffect } from "react";
import { useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withSpring, type SharedValue } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { MOTION_ENABLED, motionTo, springOf } from "../../motion/motion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { FOCUS_SCALES } from "../../render/focusScale";

/**
 * Ce qui arrive à l'écran du lecteur MONTE (Apple TV) : 34 points, sur le
 * ressort des pages, un morceau après l'autre — le titre, la barre, les
 * durées, les commandes ; un encart du coin, d'un bloc. Ailleurs, un fondu
 * seul : un glissement ou un fondu, jamais les deux.
 *
 * L'opacité se pose sur chaque MORCEAU, jamais sur l'habillage entier : un
 * groupe plein cadre à demi transparent se compose hors écran, à la taille de
 * la dalle.
 */

/** Un contenu qui arrive monte, au lieu de fondre sur place. */
const RISES = FOCUS_SCALES && MOTION_ENABLED;
const RISE = 34;
const STEP_MS = 42;
/** Ce que l'habillage descend en s'effaçant à l'inactivité. */
const SINK = 26;
const PAGE = springOf(TV_MOTION.spring.scroll);

export interface ChromeMotion {
  /** L'habillage est là : 1 entier, 0 parti. */
  fade: SharedValue<number>;
  /** Où en est la montée, en rangs : le rang `i` est posé à `i + 1`. */
  rises: readonly SharedValue<number>[];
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
  const reduced = useReducedMotion();
  const fade = useSharedValue(shown ? 1 : 0);
  const sinks = useSharedValue(1);
  const first = useSharedValue(1);
  const second = useSharedValue(1);
  const third = useSharedValue(1);
  const fourth = useSharedValue(1);
  useLayoutEffect(() => {
    const rises = [first, second, third, fourth];
    if (!shown) {
      sinks.value = relayed || !RISES ? 0 : 1;
      fade.value = motionTo(0, relayed ? "handoff" : "chrome", reduced);
      return;
    }
    if (relayed || !RISES || reduced) {
      for (const rise of rises) rise.value = 1;
      fade.value = motionTo(1, relayed ? "handoff" : "chrome", reduced);
      return;
    }
    fade.value = 1;
    rises.forEach((rise, i) => {
      rise.value = 0;
      rise.value = withDelay(i * STEP_MS, withSpring(1, PAGE));
    });
    // `relayed` se lit au moment du geste : il ne relance rien.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shown, reduced]);
  return { fade, rises: [first, second, third, fourth], sinks };
}

/** Un morceau de l'habillage, de rang `rank`. */
export function useChromeRow({ fade, rises, sinks }: ChromeMotion, rank: number) {
  const rise = rises[rank];
  return useAnimatedStyle(() => ({
    // Jamais tout à fait 0 : tvOS tiendrait pour caché le bouton qui y attend le focus.
    opacity: Math.max(SWAP_FLOOR, Math.min(1, rise.value) * fade.value),
    transform: [{ translateY: RISE * (1 - rise.value) + SINK * sinks.value * (1 - fade.value) }],
  }));
}

/** L'arrivée d'un encart du coin, à son montage : il monte (Apple TV), ou fond. */
export function useCornerArrival() {
  const reduced = useReducedMotion();
  const still = reduced || !MOTION_ENABLED;
  const p = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (!still) p.value = RISES ? withSpring(1, PAGE) : motionTo(1, "chrome");
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return useAnimatedStyle(() => ({
    opacity: Math.max(SWAP_FLOOR, Math.min(1, p.value)),
    transform: [{ translateY: RISES ? RISE * (1 - p.value) : 0 }],
  }));
}
