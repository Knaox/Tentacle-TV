import { useEffect } from "react";
import { Easing, useAnimatedStyle, useSharedValue, withDelay, withRepeat, withSequence, withTiming, type SharedValue } from "react-native-reanimated";
import { useCalm } from "../../motion/calm";
import { MOTION_ENABLED } from "../../motion/motion";
import { useStill } from "../../motion/stillness";
import { RENDER } from "../../render/renderProfile";

/**
 * LE REGARD de la mascotte (Apple TV) : elle regarde ce qu'il faut lire, à sa
 * gauche, puis le code qu'elle tient, et cligne de temps en temps. Quelques
 * tours, puis elle se tient tranquille : rien ne tourne sans fin sur un écran
 * qu'on a laissé ouvert. Un nouveau code la réveille (`wake`).
 */

const GAZE = { delayMs: 1000, roundMs: 8000, rounds: 4 };
const BLINK = { delayMs: 2000, lidMs: 88, restMs: 5024, rounds: 7, closed: 0.06 };

export interface MascotGaze {
  /** 0 → 1 : un tour du regard. */
  clock: SharedValue<number>;
  /** 1 : ouvert. */
  lid: SharedValue<number>;
  /** 0 → 1 : elle baisse les yeux sur ce qu'elle vient de recevoir. */
  glad: SharedValue<number>;
}

export function useMascotGaze(wake: string, glad: boolean): MascotGaze {
  const covered = useStill();
  const still = useCalm() || !MOTION_ENABLED || !RENDER.travel || covered;
  const clock = useSharedValue(0);
  const lid = useSharedValue(1);
  const down = useSharedValue(0);
  useEffect(() => {
    if (still) return undefined;
    clock.value = 0;
    clock.value = withDelay(GAZE.delayMs, withRepeat(withTiming(1, { duration: GAZE.roundMs, easing: Easing.linear }), GAZE.rounds, false));
    const { closed, lidMs, restMs } = BLINK;
    lid.value = withDelay(BLINK.delayMs, withRepeat(withSequence(
      withTiming(closed, { duration: lidMs }), withTiming(1, { duration: lidMs }), withDelay(restMs, withTiming(1, { duration: 1 })),
    ), BLINK.rounds, false));
    return () => {
      clock.value = 0;
      lid.value = 1;
    };
  }, [still, wake, clock, lid]);
  useEffect(() => {
    down.value = still ? 0 : withTiming(glad ? 1 : 0, { duration: 200 });
  }, [glad, still, down]);
  return { clock, lid, glad: down };
}

interface Point { x: number; y: number }

/** D'un repère à l'autre, en sortie douce. */
function between(t: number, from: number, to: number): number {
  "worklet";
  const u = Math.min(1, Math.max(0, (t - from) / (to - from)));
  return u * (2 - u);
}

/** Où va une pupille au fil d'un tour : devant elle, à gauche (`aside`), sur le code (`below`), devant elle. `unit` : les points par unité du dessin. */
export function usePupil({ clock, glad }: MascotGaze, aside: Point, below: Point, unit: number) {
  return useAnimatedStyle(() => {
    const t = clock.value;
    const toAside = between(t, 0.2, 0.25);
    const toBelow = between(t, 0.5, 0.56);
    const home = 1 - between(t, 0.88, 1);
    const at = (left: number, down: number) => (left * toAside * (1 - toBelow) + down * toBelow) * home;
    const x = at(aside.x, below.x) * (1 - glad.value);
    const y = at(aside.y, below.y) * (1 - glad.value) + 3 * glad.value;
    return { transform: [{ translateX: x * unit }, { translateY: y * unit }] };
  });
}
