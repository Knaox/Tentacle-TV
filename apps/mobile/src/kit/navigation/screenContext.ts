/** Ce qu'un écran de la pile peut savoir de lui-même : son ouverture, et d'où l'on vient. */
import { createContext, useContext, useMemo } from "react";
import type { PanGesture } from "react-native-gesture-handler";
import type { SharedValue } from "react-native-reanimated";
import type { MotionEntry } from "./motionEntry";

export interface ScreenHandle {
  entry: MotionEntry;
  /** Le premier écran de sa pile : rien à refermer. */
  root: boolean;
  back: () => void;
  /** Le geste qui tire l'écran : ce qui défile dedans attend qu'il ait décidé (`PullGuard`). */
  pull: PanGesture;
}

export const ScreenHandleContext = createContext<ScreenHandle | null>(null);

export function useScreenHandle(): ScreenHandle | null {
  return useContext(ScreenHandleContext);
}

/** L'ouverture de l'écran, de 0 (à sa place d'origine) à 1 (ouvert) ; elle suit le doigt. `null` hors de la pile. */
export function useScreenMotion(): { progress: SharedValue<number>; settled: SharedValue<number> } | null {
  const handle = useScreenHandle();
  return useMemo(() => (handle ? { progress: handle.entry.p, settled: handle.entry.settled } : null), [handle]);
}
