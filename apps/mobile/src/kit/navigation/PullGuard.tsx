/**
 * Autour d'une liste ou d'une page qui défile : elle attend que l'écran ait décidé s'il prend le doigt (cinq
 * points, au premier mouvement). Sans elle, un doigt rapide fait partir la liste avant, et l'écran ne se tire
 * jamais. `ScreenScroll` la pose ; une `FlatList` à soi la prend autour d'elle.
 */
import { useMemo, type ReactElement } from "react";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import { useScreenHandle } from "./screenContext";

export function PullGuard({ children }: { children: ReactElement }) {
  const pull = useScreenHandle()?.pull;
  const native = useMemo(() => {
    const gesture = Gesture.Native();
    return pull ? gesture.requireExternalGestureToFail(pull) : gesture;
  }, [pull]);
  return <GestureDetector gesture={native}>{children}</GestureDetector>;
}
