/** Ce qui passe SOUS les pièces fixes du haut : l'image de l'écran, ou sa page. */
import { useContext, useEffect, useState } from "react";
import { NavigationContext } from "@react-navigation/native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { statusInkAt, type StatusInk } from "../theme";
import { NOBODY, useShellMotion, type SceneEdge } from "./ShellMotion";

export interface PageUnder {
  scrollY: SharedValue<number>;
  edge: SharedValue<SceneEdge>;
}

/** La page regardée, quel que soit l'écran : pour l'heure du téléphone. */
export function useWatchedPage(): PageUnder {
  const shell = useShellMotion();
  const scrollY = useSharedValue(0);
  const edge = useSharedValue<SceneEdge>(NOBODY);
  return { scrollY: shell?.scrollY ?? scrollY, edge: shell?.edge ?? edge };
}

/**
 * La page regardée tant que l'écran qui porte l'appelant est devant. Un écran le recouvre : il garde ce qu'il avait,
 * et l'en-tête qu'on revoit en tirant la fiche n'a pas changé.
 */
export function useOwnPage(): PageUnder {
  const watched = useWatchedPage();
  const navigation = useContext(NavigationContext);
  const front = useSharedValue(true);
  const scrollY = useSharedValue(0);
  const edge = useSharedValue<SceneEdge>(NOBODY);
  useEffect(() => {
    if (!navigation) return undefined;
    front.value = navigation.isFocused();
    const offFocus = navigation.addListener("focus", () => { front.value = true; });
    const offBlur = navigation.addListener("blur", () => { front.value = false; });
    return () => { offFocus(); offBlur(); };
  }, [navigation, front]);
  useAnimatedReaction(
    () => ({ on: front.value, y: watched.scrollY.value, edge: watched.edge.value }),
    (now) => {
      if (!now.on) return;
      scrollY.value = now.y;
      if (edge.value !== now.edge) edge.value = now.edge;
    },
    [watched.scrollY, watched.edge],
  );
  return { scrollY, edge };
}

/** L'encre à `middle` points du haut : `light` tant que l'image est dessous. Un rendu par bascule, jamais par image. */
export function useInkOver(page: PageUnder, middle: number): StatusInk {
  return useInkLead(page, middle).ink;
}

/** La même, et sur le fil d'interface dès que le bord passe : le JavaScript, occupé à monter des rangées, la rend parfois tard. */
export function useInkLead({ scrollY, edge }: PageUnder, middle: number): { ink: StatusInk; shown: SharedValue<StatusInk> } {
  const [ink, setInk] = useState<StatusInk>("dark");
  const shown = useSharedValue<StatusInk>("dark");
  useAnimatedReaction(() => statusInkAt(edge.value.at, scrollY.value, middle, shown.value), (next) => {
    if (next === shown.value) return;
    shown.value = next;
    runOnJS(setInk)(next);
  }, [edge, scrollY, middle]);
  return { ink, shown };
}
