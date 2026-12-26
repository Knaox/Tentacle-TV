/** La barre monte avec le clavier pendant la recherche : le champ est dedans. */
import { useEffect } from "react";
import { Keyboard, type KeyboardEvent } from "react-native";
import { useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { EASE, isCalm } from "../../motion";

const GAP = 8;

export function useKeyboardLift(enabled: boolean, bottom: number): SharedValue<number> {
  const lift = useSharedValue(0);
  useEffect(() => {
    if (!enabled) {
      lift.value = withTiming(0, { duration: isCalm() ? 0 : 220, easing: EASE });
      return undefined;
    }
    const to = (value: number, e: KeyboardEvent) => {
      lift.value = withTiming(value, { duration: isCalm() ? 0 : e.duration || 250, easing: EASE });
    };
    // iOS annonce le clavier AVANT qu'il ne bouge ; Android ne le dit qu'après. Les évènements qui
    // n'existent pas sur une plateforme n'arrivent simplement jamais.
    const show = (e: KeyboardEvent) => to(Math.max(0, e.endCoordinates.height - bottom + GAP), e);
    const hide = (e: KeyboardEvent) => to(0, e);
    const subs = [
      Keyboard.addListener("keyboardWillShow", show),
      Keyboard.addListener("keyboardDidShow", show),
      Keyboard.addListener("keyboardWillHide", hide),
      Keyboard.addListener("keyboardDidHide", hide),
    ];
    return () => subs.forEach((sub) => sub.remove());
  }, [enabled, bottom, lift]);
  return lift;
}
