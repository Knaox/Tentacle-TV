/**
 * Le défilement d'un écran, branché une fois : tirer pour refermer quand on est en haut, la barre qui se
 * replie et revient, le voile de l'en-tête, la page qui remonte quand on retouche son onglet.
 */
import { useCallback, useContext, useEffect } from "react";
import { NavigationContext } from "@react-navigation/native";
import {
  runOnJS, runOnUI, scrollTo, useAnimatedRef, useAnimatedScrollHandler, useSharedValue, type SharedValue,
} from "react-native-reanimated";
import type Animated from "react-native-reanimated";
import { nextFold, UNFOLDED } from "../shell/foldRule";
import { useShellMotion } from "../shell/ShellMotion";
import { onTabAgain, setShell } from "../shell/shellStore";
import { useScreenHandle } from "./screenContext";
import { NO_DRAG, placeOnLeave, type Drag } from "./scrollLeave";

const setFolded = (folded: boolean) => setShell({ folded });

export interface ScreenScrollOptions {
  /** Votre propre lecture du défilement (parallaxe), sur le fil d'interface. */
  onScrollY?: (y: number) => void;
}

export function useScreenScroll({ onScrollY }: ScreenScrollOptions = {}) {
  const entry = useScreenHandle()?.entry ?? null;
  const shell = useShellMotion();
  const navigation = useContext(NavigationContext);
  const ref = useAnimatedRef<Animated.ScrollView>();
  const scrollY = useSharedValue(0);
  const top = entry?.scrollTop ?? null;
  const shared = shell?.scrollY ?? null;
  const fold = shell?.fold ?? null;
  // Seul l'écran de devant commande la coquille : une liste recouverte dit encore un défilement en partant, et la barre
  // se repliait sur la page qui venait de s'ouvrir.
  const front = useSharedValue(false);
  const drag = useSharedValue<Drag>(NO_DRAG);
  const movedAt = useSharedValue(-Infinity);
  // Quittée en plein mouvement : où elle est tenue jusqu'à ce qu'elle revienne.
  const held = useSharedValue<number | null>(null);

  /** L'écran prend la main : la barre est dépliée, l'en-tête lit SA place. */
  const take = useCallback(() => {
    runOnUI((y: SharedValue<number>) => {
      "worklet";
      front.value = true;
      held.value = null;
      if (top) top.value = y.value;
      if (shared) shared.value = y.value;
      if (fold) fold.value = { ...UNFOLDED, lastY: y.value };
    })(scrollY);
    setFolded(false);
  }, [top, shared, fold, scrollY, front, held]);

  useEffect(() => {
    if (!navigation || navigation.isFocused()) take();
    const offFocus = navigation?.addListener("focus", take);
    const offBlur = navigation?.addListener("blur", () => {
      front.value = false;
      // Une liste qui défile par ses propres moyens n'a pas de vue ici : rien à tenir.
      if (!ref.current) return;
      runOnUI(() => {
        "worklet";
        held.value = placeOnLeave(performance.now(), scrollY.value, movedAt.value, drag.value);
        if (held.value !== null) scrollTo(ref, 0, held.value, false);
      })();
    });
    return () => { offFocus?.(); offBlur?.(); };
  }, [navigation, take, front, held, scrollY, movedAt, drag, ref]);

  useEffect(() => onTabAgain(() => {
    // Sans vue attachée (une liste qui remonte par ses propres moyens), il n'y a rien à faire défiler.
    if (!ref.current || (navigation && !navigation.isFocused())) return;
    runOnUI(() => {
      "worklet";
      scrollTo(ref, 0, 0, true);
    })();
  }), [navigation, ref]);

  const onScroll = useAnimatedScrollHandler({
    onBeginDrag: (event) => { drag.value = { from: event.contentOffset.y, at: performance.now(), down: true }; },
    onEndDrag: () => { drag.value = { ...drag.value, down: false }; },
    onScroll: (event) => {
      const y = event.contentOffset.y;
      if (held.value !== null && Math.abs(y - held.value) >= 1) {
        scrollTo(ref, 0, held.value, false);
        return;
      }
      movedAt.value = performance.now();
      scrollY.value = y;
      if (top) top.value = y;
      if (shared && front.value) shared.value = y;
      if (fold && front.value) {
        const was = fold.value.folded;
        fold.value = nextFold(fold.value, y, event.contentSize.height - event.layoutMeasurement.height - y);
        if (fold.value.folded !== was) runOnJS(setFolded)(fold.value.folded);
      }
      if (onScrollY) onScrollY(y);
    },
  }, [top, shared, fold, onScrollY]);

  return { ref, onScroll, scrollEventThrottle: 1 as const, scrollY };
}
