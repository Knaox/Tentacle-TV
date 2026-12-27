/**
 * Où en est le défilement, par grands pas : ce qui est loin de l'écran ne se monte pas, et une page suivante se demande un
 * peu avant qu'on y arrive. Un pas ne coûte rien au fil d'interface ; seul ce qui change d'état se redessine.
 */
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import { useWindowDimensions, type View } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";

const STEP = 260;
type Steps = { subscribe: (tell: () => void) => () => void };
const Context = createContext<Steps | null>(null);
export const ScrollStepsProvider = Context.Provider;

export function useScrollSteps(): { steps: Steps; scrolled: SharedValue<number> } {
  const scrolled = useSharedValue(0);
  const watchers = useRef(new Set<() => void>());
  const tell = useCallback(() => watchers.current.forEach((one) => one()), []);
  useAnimatedReaction(() => Math.round(scrolled.value / STEP), (now, was) => { if (was !== null && now !== was) runOnJS(tell)(); });
  const steps = useMemo<Steps>(() => ({ subscribe: (one) => { watchers.current.add(one); return () => { watchers.current.delete(one); }; } }), []);
  return { steps, scrolled };
}

/** Ce bloc est-il près de l'écran ? `ahead` : combien d'écrans d'avance. Hors d'une page qui défile : toujours. */
export function useNear(first: boolean, ahead = 1.2): { near: boolean; ref: React.RefObject<View | null>; check: () => void } {
  const steps = useContext(Context);
  const { height } = useWindowDimensions();
  const ref = useRef<View>(null);
  const [near, setNear] = useState(first || steps === null);
  const check = useCallback(() => {
    if (!steps) return;
    ref.current?.measureInWindow((_x, y, _w, tall) => {
      // Une vue pas encore posée se mesure à zéro : on ne sait rien, on attend.
      if (tall > 0) setNear(y < height * (1 + ahead) && y + tall > -height * ahead);
    });
  }, [steps, height, ahead]);
  useEffect(() => steps?.subscribe(check), [steps, check]);
  return { near, ref, check };
}
