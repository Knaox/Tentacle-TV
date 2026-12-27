/**
 * La liste avance au-dessus de ce qu'on regarde (`leadRule.ts`) : la mise en page qui retire ces lignes ajoute leur hauteur en
 * marge, d'un même coup, et rien ne bouge à l'écran. Au repos, le doigt parti et l'élan fini, la marge se rend : le contenu
 * remonte et le défilement avec lui, dans la même image du fil d'interface. `lead` : les rangs retenus depuis l'ouverture.
 */
import { useCallback, useRef, useState } from "react";
import { runOnJS, useAnimatedProps, useAnimatedReaction, useAnimatedStyle, useSharedValue, withDelay, withTiming, type SharedValue } from "react-native-reanimated";

/** Le doigt levé, l'élan part un instant après : le repos se confirme. */
const REST_MS = 180;

export function useLeadMargin(lead: number, rowHeight: number, scrollY: SharedValue<number>) {
  /** Les rangs déjà rendus : le bas de la liste s'en raccourcit. */
  const [given, setGiven] = useState(0);
  const shift = useSharedValue(0);
  const offset = useSharedValue(-1);
  const laid = useSharedValue(0);
  const rest = useSharedValue(1);
  const leadRef = useRef(lead);
  leadRef.current = lead;

  useAnimatedReaction(
    () => (rest.value === 1 ? laid.value * rowHeight + shift.value : 0),
    (by) => {
      if (by === 0) return;
      shift.value = -laid.value * rowHeight;
      // Un même écrit pour les deux, par les propriétés animées : `scrollTo` part une ou deux images avant le style, et la
      // liste saute. Un rien de plus une fois sur deux : la même place, redemandée, ne serait pas réécrite.
      const next = Math.max(0, scrollY.value - by);
      offset.value = next === offset.value ? next + 0.01 : next;
      runOnJS(setGiven)(laid.value);
    },
    [rowHeight],
  );

  const moving = useCallback(() => {
    "worklet";
    rest.value = 0;
  }, [rest]);
  const resting = useCallback(() => {
    "worklet";
    rest.value = withDelay(REST_MS, withTiming(1, { duration: 0 }));
  }, [rest]);
  /** La marge est à l'écran : elle peut se rendre. */
  const onLayout = useCallback(() => { laid.value = leadRef.current; }, [laid]);
  const shifted = useAnimatedStyle(() => ({ transform: [{ translateY: shift.value }] }));
  const scroll = useAnimatedProps((): { contentOffset?: { x: number; y: number } } => (offset.value < 0 ? {} : { contentOffset: { x: 0, y: offset.value } }));
  return { moving, resting, onLayout, scroll, style: [{ marginTop: lead * rowHeight, marginBottom: -given * rowHeight }, shifted] };
}
