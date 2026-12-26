/**
 * LE TITRE VISÉ dans le ruban : le mur y défile, l'affiche s'entoure, la page prend ses couleurs. Le doigt levé, tout
 * reste un instant, puis la page reprend les siennes.
 */
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { runOnUI, scrollTo, type SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { useKitSize, useLook, type GridLayout, type SkinFace } from "@/kit";
import type { useScreenScroll } from "@/kit/navigation";
import { rowHeight } from "./PosterWall";

const LINGER_MS = 900;
/** Où tombe le titre visé : au tiers de l'écran, au-dessus du pouce. */
const PLACE = 0.36;

export function useAimedLook(): { aimed: TitleTile | null; setAimed: (tile: TitleTile | null) => void; face: SkinFace | undefined } {
  const [aimed, setAimed] = useState<TitleTile | null>(null);
  const face = useLook({ id: aimed?.id ?? "", pictures: aimed?.poster ? [aimed.poster] : [] });
  return { aimed, setAimed, face };
}

export function useAim({ tiles, grid, scroll, top, setAimed, hold }: {
  tiles: readonly TitleTile[];
  /** La grille du mur, telle qu'il se dessine. */
  grid: RefObject<GridLayout>;
  scroll: ReturnType<typeof useScreenScroll>;
  top: SharedValue<number>;
  setAimed: (tile: TitleTile | null) => void;
  hold: (held: boolean) => void;
}): (tile: TitleTile | null) => void {
  const { height } = useKitSize();
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  return useCallback((tile) => {
    clearTimeout(timer.current);
    if (!tile) {
      timer.current = setTimeout(() => setAimed(null), LINGER_MS);
      return;
    }
    hold(true);
    setAimed(tile);
    const row = Math.floor(tiles.indexOf(tile) / grid.current.columns);
    const { ref } = scroll;
    const step = rowHeight(grid.current);
    runOnUI(() => {
      "worklet";
      scrollTo(ref, 0, Math.max(0, top.value + row * step - height * PLACE), true);
    })();
  }, [tiles, grid, scroll, top, height, setAimed, hold]);
}
