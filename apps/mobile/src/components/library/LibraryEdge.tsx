/**
 * LE BORD DROIT d'une bibliothèque, dans sa marge : le ruban des couleurs, ou les repères du tri (lettres, décennies, notes).
 * Il tient toute la hauteur du mur et dit où l'on en est.
 */
import { memo } from "react";
import { StyleSheet } from "react-native";
import { useDerivedValue, type SharedValue } from "react-native-reanimated";
import { ColorSpine } from "@/components/catalog/ColorSpine";
import { EDGE_FEWEST, EDGE_INSET } from "@/components/catalog/edge";
import { MarkSpine } from "@/components/catalog/MarkSpine";
import type { DrawnGrid } from "@/components/catalog/useAim";
import { useKitSize } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { BAR } from "@/kit/shell/barGeometry";
import type { Wall } from "./useWall";

interface LibraryEdgeProps {
  wall: Wall;
  scrollY: SharedValue<number>;
  /** Où commence le mur dans la page. */
  top: SharedValue<number>;
  grid: SharedValue<DrawnGrid>;
  /** Ce que la tête de la page occupe, au repos. */
  head: number;
  onAim: (index: number) => void;
  follow: (index: number) => void;
}

/** Deux repères au moins, sinon le bord ne mène nulle part. */
export const hasMarks = (wall: Wall): boolean => wall.marks.length > 1 && wall.tiles.length >= EDGE_FEWEST;

export const LibraryEdge = memo(function LibraryEdge({ wall, scrollY, top, grid, head, onAim, follow }: LibraryEdgeProps) {
  const { pad } = useKitSize();
  const insets = useShellInsets();
  const { length } = wall.tiles;
  const sky = insets.top;
  const here = useDerivedValue(() => {
    const y = scrollY.value + sky - top.value;
    if (scrollY.value < 8 || y <= 0) return 0;
    return Math.min(length - 1, Math.max(1, Math.floor(y / grid.value.step) * grid.value.columns));
  }, [sky, length]);
  const ribbon = pad ? null : wall.order?.ribbon ?? null;
  if (!ribbon && !hasMarks(wall)) return null;
  return (
    <NoPull style={[st.edge, { top: insets.top + head, bottom: insets.bottom - BAR.breath + 12, right: ribbon ? EDGE_INSET : pad ? 12 : 0 }]}>
      {ribbon
        ? <ColorSpine ribbon={ribbon} tiles={wall.tiles} vertical onAim={onAim} follow={follow} here={here} style={st.fill} />
        : <MarkSpine marks={wall.marks} tiles={wall.tiles} onAim={onAim} follow={follow} here={here} style={st.fill} />}
    </NoPull>
  );
});

const st = StyleSheet.create({ edge: { position: "absolute" }, fill: { flex: 1 } });
