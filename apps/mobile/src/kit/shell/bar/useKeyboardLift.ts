/** La barre monte avec le clavier pendant la recherche : le champ est dedans. */
import { useEffect } from "react";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { EASE, isCalm } from "../../motion";
import { onKeyboard } from "../keyboard";

const GAP = 8;

export function useKeyboardLift(enabled: boolean, bottom: number): SharedValue<number> {
  const lift = useSharedValue(0);
  const safeBottom = useSafeAreaInsets().bottom;
  useEffect(() => {
    if (!enabled) {
      lift.value = withTiming(0, { duration: isCalm() ? 0 : 220, easing: EASE });
      return undefined;
    }
    return onKeyboard(safeBottom, (cover, duration) => {
      lift.value = withTiming(cover === 0 ? 0 : Math.max(0, cover - bottom + GAP), { duration: isCalm() ? 0 : duration, easing: EASE });
    });
  }, [enabled, bottom, safeBottom, lift]);
  return lift;
}
