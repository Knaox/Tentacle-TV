import { useLayoutEffect } from "react";
import { makeMutable } from "react-native-reanimated";
import { RENDER } from "../render/renderProfile";
import { useCalm } from "./calm";
import { MOTION_ENABLED, motionTo } from "./motion";

/**
 * La PROFONDEUR de la page : un volet se pose par-dessus, la page recule d'un
 * pas ; il s'en va, elle revient. Une seule valeur pour toute l'app — un volet
 * dans une `Modal` n'est pas un enfant de la page qu'il couvre. Le volet la
 * règle (`useCoversPage`), la page la lit (`PageBody`).
 */
export const pageDepth = makeMutable(0);

/** Plusieurs volets l'un sur l'autre : la page ne revient qu'au départ du dernier. */
let covers = 0;

/** À appeler dans ce qui couvre une page (`SidePanel`) : elle recule tant qu'il est monté. */
export function useCoversPage(): void {
  const still = useCalm() || !MOTION_ENABLED;
  useLayoutEffect(() => {
    if (!RENDER.travel) return undefined;
    covers += 1;
    if (covers === 1) pageDepth.value = motionTo(1, "depth", still);
    return () => {
      covers -= 1;
      if (covers === 0) pageDepth.value = motionTo(0, "depth", still);
    };
  }, [still]);
}
