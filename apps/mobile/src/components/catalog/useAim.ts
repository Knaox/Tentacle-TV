/**
 * LE TITRE VISÉ dans le ruban : le mur y défile, l'affiche s'entoure, la page prend ses couleurs. Le doigt levé, tout
 * reste un instant, puis la page reprend les siennes.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { scrollTo, type SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { useKitSize, useLook, type SkinFace } from "@/kit";
import type { useScreenScroll } from "@/kit/navigation";

const LINGER_MS = 900;
/** Le doigt s'arrête sur un titre : alors seulement l'affiche s'entoure et la page se teinte. */
const REST_MS = 110;
/** Où tombe le titre visé : au tiers de l'écran, au-dessus du pouce. */
const PLACE = 0.36;

export function useAimedLook(): { aimed: TitleTile | null; setAimed: (tile: TitleTile | null) => void; face: SkinFace | undefined } {
  const [aimed, setAimed] = useState<TitleTile | null>(null);
  const face = useLook({ id: aimed?.id ?? "", pictures: aimed?.poster ? [aimed.poster] : [] });
  return { aimed, setAimed, face };
}

/** La grille telle qu'elle se dessine, lue sur le fil d'interface : ses colonnes, la hauteur d'une rangée. */
export interface DrawnGrid { columns: number; step: number }

export function useAim({ tiles, grid, scroll, top, setAimed, hold }: {
  tiles: readonly TitleTile[];
  grid: SharedValue<DrawnGrid>;
  scroll: ReturnType<typeof useScreenScroll>;
  top: SharedValue<number>;
  setAimed: (tile: TitleTile | null) => void;
  hold: (held: boolean) => void;
}): { aim: (index: number) => void; follow: (index: number) => void } {
  const { height } = useKitSize();
  const { ref } = scroll;
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const aim = useCallback((index: number) => {
    clearTimeout(timer.current);
    if (index < 0) {
      timer.current = setTimeout(() => setAimed(null), LINGER_MS);
      return;
    }
    hold(true);
    timer.current = setTimeout(() => setAimed(tiles[index] ?? null), REST_MS);
  }, [tiles, setAimed, hold]);
  /** Le mur suit le doigt sans attendre React. */
  const follow = useCallback((index: number) => {
    "worklet";
    const { columns, step } = grid.value;
    scrollTo(ref, 0, Math.max(0, top.value + Math.floor(index / columns) * step - height * PLACE), false);
  }, [ref, grid, top, height]);
  return { aim, follow };
}
