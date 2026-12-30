import { createContext, memo, useContext, useLayoutEffect, useMemo, useRef, type ReactNode } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { RENDER } from "../render/renderProfile";
import { useCalm } from "./calm";
import { MOTION_ENABLED } from "./motion";
import { springAt, springMs } from "./spring";
import { useStill } from "./stillness";
import { SWAP_FLOOR } from "./useSwap";

/**
 * UN CONTENU QUI ARRIVE : ses morceaux montent à leur place l'un après l'autre
 * (`js/mouvement.js`, `rise`). Apple TV seulement ; ailleurs, `Rise` n'est
 * qu'une vue, et la page arrive dans son seul fondu.
 *
 *   <RiseGroup delayMs={60}>
 *     <Rise index={0}><DisplayTitle … /></Rise>
 *     <Rise index={1}><MetaLine … /></Rise>
 *   </RiseGroup>
 *
 * - `delayMs` : 60 à l'arrivée d'une page, 190 quand son image s'envole d'une
 *   carte (`useFlight` : `riseDelayMs`) ; `dy` : 34, 22 pour un texte qui en
 *   remplace un autre, 12 pour une ligne de grille ; `stepMs` : 42, 36, 24.
 * - `trigger` : change, et ses morceaux remontent (le titre suivant d'une bande).
 *   Sans : une fois, au montage.
 *
 * UNE horloge pour tout le groupe, qui s'arrête une fois le dernier morceau
 * posé ; chaque morceau lit son propre départ dessus. Jamais une opacité nulle :
 * tvOS n'y poserait pas son focus. Au-delà de seize morceaux, ils partent
 * ensemble. Une rangée entière de cartes : `solid` — elle monte sans fondu, son
 * fondu demanderait une surface à sa taille, et la page en a déjà un.
 *
 * L'opacité d'un morceau se multiplie dans chacun de ses dessins, jamais sur son
 * image assemblée (`needsOffscreenAlphaCompositing`) : seize fondus de groupe à la
 * fois, ce serait seize surfaces hors écran à l'arrivée d'une page.
 */
export interface RiseOptions {
  delayMs?: number;
  dy?: number;
  dx?: number;
  stepMs?: number;
}

interface RiseClock extends Required<RiseOptions> {
  clock: SharedValue<number>;
}

const RiseContext = createContext<RiseClock | null>(null);
const LAST = 15;
const { response, dampingFraction } = TV_MOTION.spring.page;
const SETTLE_MS = springMs(TV_MOTION.spring.page);

export function RiseGroup({ delayMs = 60, dy = 34, dx = 0, stepMs = 42, trigger, children }: RiseOptions & { trigger?: string | number; children: ReactNode }) {
  const still = useCalm() || !MOTION_ENABLED || !RENDER.travel;
  // Sous l'ouverture, la page est là, posée : son arrivée est déjà jouée ; la suite (`trigger`) se verra.
  const covered = useStill();
  const end = delayMs + LAST * stepMs + SETTLE_MS;
  const clock = useSharedValue(still || covered ? end : 0);
  const played = useRef<string | number | null>(covered ? trigger ?? "" : null);
  useLayoutEffect(() => {
    if (still || played.current === (trigger ?? "")) return;
    played.current = trigger ?? "";
    clock.value = 0;
    clock.value = withTiming(end, { duration: end, easing: Easing.linear });
  }, [still, trigger, end, clock]);
  const value = useMemo(() => (still ? null : { clock, delayMs, dy, dx, stepMs }), [still, clock, delayMs, dy, dx, stepMs]);
  return <RiseContext.Provider value={value}>{children}</RiseContext.Provider>;
}

export const Rise = memo(function Rise({ index, solid = false, style, children }: { index: number; solid?: boolean; style?: StyleProp<ViewStyle>; children?: ReactNode }) {
  const rise = useContext(RiseContext);
  if (!rise) return <View pointerEvents="box-none" style={style}>{children}</View>;
  return <RisingPart rise={rise} index={index} solid={solid} style={style}>{children}</RisingPart>;
});

function RisingPart({ rise, index, solid, style, children }: { rise: RiseClock; index: number; solid: boolean; style?: StyleProp<ViewStyle>; children?: ReactNode }) {
  const { clock, delayMs, dy, dx, stepMs } = rise;
  const from = delayMs + Math.min(index, LAST) * stepMs;
  const part = useAnimatedStyle(() => {
    const at = springAt(clock.value - from, response, dampingFraction);
    return { opacity: solid ? 1 : Math.max(SWAP_FLOOR, at), transform: [{ translateX: dx * (1 - at) }, { translateY: dy * (1 - at) }] };
  }, [from, dx, dy, solid]);
  return <Animated.View needsOffscreenAlphaCompositing={false} pointerEvents="box-none" style={[style, part]}>{children}</Animated.View>;
}
