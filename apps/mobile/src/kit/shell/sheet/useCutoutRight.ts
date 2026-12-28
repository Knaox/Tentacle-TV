/**
 * Ce que l'encoche ou l'îlot prend VRAIMENT à droite d'un écran couché. Android le dit côté par côté ; iOS rend la même marge des
 * deux côtés, que l'îlot y soit ou non : c'est le sens de l'écran qui tranche. Écran couché seulement, et en lecture : rien n'est
 * verrouillé ici (`player/screen/useTurn`).
 */
import { useEffect, useState } from "react";
import { Platform } from "react-native";
import { addOrientationChangeListener, getOrientationAsync, Orientation, removeOrientationChangeListener } from "expo-screen-orientation";
import { cutoutRight, type CutoutSide } from "./sheetGeometry";

const SIDES: Partial<Record<Orientation, CutoutSide>> = { [Orientation.LANDSCAPE_LEFT]: "right", [Orientation.LANDSCAPE_RIGHT]: "left" };

export function useCutoutRight(safe: { left: number; right: number }): number {
  const asks = Platform.OS === "ios" && safe.right > 0;
  const [side, setSide] = useState<CutoutSide>("unknown");
  useEffect(() => {
    if (!asks) return undefined;
    let here = true;
    const hear = (orientation: Orientation) => { if (here) setSide(SIDES[orientation] ?? "unknown"); };
    getOrientationAsync().then(hear, () => undefined);
    const heard = addOrientationChangeListener((event) => hear(event.orientationInfo.orientation));
    return () => { here = false; removeOrientationChangeListener(heard); };
  }, [asks]);
  return cutoutRight(safe, asks ? side : "unknown");
}
