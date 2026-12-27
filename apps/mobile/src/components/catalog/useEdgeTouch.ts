/**
 * LE DOIGT SUR LE BORD D'UN MUR : le ruban de couleurs, les lettres. Il se pose n'importe où, le mur y va ; il glisse, le mur
 * suit sans attendre React. Ce que l'écran en dit (un nom, une vibration) vient au plus tant de fois par seconde.
 */
import { useCallback, useMemo, useRef, useState } from "react";
import type { LayoutChangeEvent } from "react-native";
import { Gesture, type PanGesture } from "react-native-gesture-handler";
import { runOnJS, useSharedValue, type SharedValue } from "react-native-reanimated";
import { timeTo } from "@/kit/motion";
import { haptic } from "@/utils/haptics";

/** Entre deux noms dits. */
const PACE_MS = 70;

export interface EdgeTouch {
  gesture: PanGesture;
  measure: (event: LayoutChangeEvent) => void;
  /** Le titre visé, tel que React le sait ; -1 : aucun. */
  aimed: number;
  /** La longueur du bord, la place du doigt dessus, en points ; 0 à 1 : le doigt posé. */
  long: SharedValue<number>;
  along: SharedValue<number>;
  held: SharedValue<number>;
}

export function useEdgeTouch({ vertical, spot, follow, onAim, notch }: {
  vertical: boolean;
  /** Le rang du titre à cette part du bord ; -1 : aucun. Un worklet. */
  spot: (at: number) => number;
  /** Le mur y défile. Un worklet. */
  follow: (index: number) => void;
  /** Le titre visé ; -1 : le doigt s'est levé. */
  onAim: (index: number) => void;
  /** Ce qui se sent sous le doigt : une vibration quand il change. Absent : à chaque titre. */
  notch?: (index: number) => number;
}): EdgeTouch {
  const [aimed, setAimed] = useState(-1);
  const long = useSharedValue(1);
  const along = useSharedValue(0);
  const held = useSharedValue(0);
  const last = useSharedValue(-1);

  // Le doigt va plus vite que React : une réponse de temps en temps, au dernier titre visé.
  const next = useRef<number | null>(null);
  const felt = useRef(-1);
  const aim = useCallback((index: number) => {
    const waiting = next.current !== null;
    next.current = index;
    if (waiting) return;
    setTimeout(() => {
      const at = next.current ?? -1;
      next.current = null;
      setAimed(at);
      const now = at < 0 ? -1 : notch ? notch(at) : at;
      if (now >= 0 && now !== felt.current) haptic("select");
      felt.current = now;
      onAim(at);
    }, PACE_MS);
  }, [onAim, notch]);

  const gesture = useMemo(() => {
    const move = (at: number) => {
      "worklet";
      along.value = Math.min(long.value, Math.max(0, at));
      const index = spot(along.value / Math.max(1, long.value));
      if (index === last.value) return;
      last.value = index;
      if (index >= 0) follow(index);
      runOnJS(aim)(index);
    };
    return Gesture.Pan()
      .minDistance(0)
      .shouldCancelWhenOutside(false)
      .onBegin((event) => { held.value = timeTo(1, 220); move(vertical ? event.y : event.x); })
      .onUpdate((event) => move(vertical ? event.y : event.x))
      .onFinalize(() => {
        held.value = timeTo(0, 320);
        last.value = -1;
        runOnJS(aim)(-1);
      });
  }, [vertical, spot, aim, follow, along, long, held, last]);

  const measure = useCallback((event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    long.value = vertical ? height : width;
  }, [vertical, long]);
  return { gesture, measure, aimed, long, along, held };
}
