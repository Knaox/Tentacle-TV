/**
 * Ce que la coquille partage sur le fil d'interface : la place de la page qui défile (le voile de
 * l'en-tête, le repli de la barre) et le voile qu'une page d'extension pose sur la barre.
 */
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useSharedValue, type SharedValue } from "react-native-reanimated";
import { fadeTo, TIME, timeTo } from "../motion";
import { UNFOLDED, type FoldState } from "./foldRule";
import { useShell } from "./shellStore";
import { NO_SCENE } from "../theme/sceneEdge";

/** Où commence la page sous l'image de l'écran regardé, dans son contenu ; et qui l'a dit. */
export interface SceneEdge { by: string; at: number }
export const NOBODY: SceneEdge = { by: "", at: NO_SCENE };

export interface ShellMotion {
  /** Le défilement de la page regardée, en points. */
  scrollY: SharedValue<number>;
  edge: SharedValue<SceneEdge>;
  fold: SharedValue<FoldState>;
  /** 0 (barre dépliée) à 1 (repliée) : ce qui suit la barre s'y accroche. */
  collapsed: SharedValue<number>;
}

/** Le voile de la coquille : une page affiche sa propre surface modale (la fiche d'une extension). */
export interface ShellVeil {
  progress: SharedValue<number>;
  active: boolean;
  dismiss: () => void;
  set: (dismiss: (() => void) | null) => void;
}

const MotionContext = createContext<ShellMotion | null>(null);
const VeilContext = createContext<ShellVeil | null>(null);

export function ShellMotionProvider({ children }: { children: ReactNode }) {
  const scrollY = useSharedValue(0);
  const edge = useSharedValue<SceneEdge>(NOBODY);
  const fold = useSharedValue<FoldState>(UNFOLDED);
  const collapsed = useSharedValue(0);
  const folded = useShell((s) => s.folded);
  useEffect(() => { collapsed.value = timeTo(folded ? 1 : 0, TIME.fold); }, [collapsed, folded]);
  const motion = useMemo(() => ({ scrollY, edge, fold, collapsed }), [scrollY, edge, fold, collapsed]);

  const progress = useSharedValue(0);
  const [active, setActive] = useState(false);
  const dismissRef = useRef<(() => void) | null>(null);
  const set = useCallback((dismiss: (() => void) | null) => {
    dismissRef.current = dismiss;
    setActive(dismiss !== null);
    progress.value = fadeTo(dismiss !== null ? 1 : 0, 220);
  }, [progress]);
  const dismiss = useCallback(() => dismissRef.current?.(), []);
  const veil = useMemo(() => ({ progress, active, dismiss, set }), [progress, active, dismiss, set]);

  return (
    <MotionContext.Provider value={motion}>
      <VeilContext.Provider value={veil}>{children}</VeilContext.Provider>
    </MotionContext.Provider>
  );
}

export function useShellMotion(): ShellMotion | null {
  return useContext(MotionContext);
}

export function useShellVeil(): ShellVeil | null {
  return useContext(VeilContext);
}
