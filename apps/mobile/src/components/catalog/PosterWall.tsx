/**
 * LE MUR D'AFFICHES : trois affiches ou trois mille, seules celles qui approchent de l'écran sont montées. Chacune est
 * posée à sa place, pas dans une rangée : quand l'ordre change, elle vole d'une place à l'autre.
 * Il vit dans une page qui défile (`WallScroll`), dont il est l'ENFANT DIRECT : sa place s'y mesure.
 */
import { memo, useMemo } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import { useSharedValue, type SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { useTranslation } from "react-i18next";
import type { GridLayout } from "@/kit";
import { useEpoch } from "./Placed";
import { useRating, useSpoken } from "./tile";
import { useRowWindow } from "./useRowWindow";
import { WallCell } from "./WallCell";
import { WallGhosts } from "./WallGhosts";

export interface PosterWallProps {
  /** Dans l'ordre de l'écran. */
  tiles: readonly TitleTile[];
  grid: GridLayout;
  scrollY: SharedValue<number>;
  /** Où commence le mur dans la page : le ruban de couleurs y fait défiler. */
  top?: SharedValue<number>;
  marked?: string | null;
  /** La couleur de chaque titre, dans l'ordre du mur : celle de son emplacement tant que son affiche n'est pas là. */
  tints?: readonly (string | undefined)[];
  /** Une sélection en cours : les clés choisies. */
  selected?: ReadonlySet<string>;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  /** La fin approche : la page suivante. */
  onEnd?: () => void;
  style?: StyleProp<ViewStyle>;
}

/** La hauteur d'une rangée, son écart compris. */
export const rowHeight = (grid: GridLayout): number => grid.cell * 1.5 + grid.rowGap;

export const PosterWall = memo(function PosterWall({
  tiles, grid, scrollY, top: outer, marked, tints, selected, onOpen, onHold, onEnd, style,
}: PosterWallProps) {
  const { t } = useTranslation("cards");
  const rating = useRating();
  const spoken = useSpoken();
  const own = useSharedValue(0);
  const top = outer ?? own;
  const row = rowHeight(grid);
  const count = Math.ceil(tiles.length / grid.columns);
  const rows = useRowWindow({ scrollY, row, count, top, onEnd });
  const epoch = useEpoch(`${grid.columns}:${grid.cell}`);
  const from = rows.from * grid.columns;
  const near = useMemo(() => tiles.slice(from, rows.to * grid.columns), [tiles, from, rows.to, grid.columns]);
  const holdLabel = onHold ? t("moreActions") : undefined;
  return (
    <View onLayout={rows.onLayout} style={[{ height: Math.max(0, count * row - grid.rowGap) }, style]}>
      <WallGhosts grid={grid} row={row} total={tiles.length} scrollY={scrollY} top={top} tints={tints} />
      {near.map((tile, i) => {
        const at = from + i;
        return (
          <WallCell
            key={tile.key} tile={tile} width={grid.cell} epoch={epoch}
            x={(at % grid.columns) * (grid.cell + grid.gap)} y={Math.floor(at / grid.columns) * row}
            rating={rating(tile.rating)} spoken={spoken(tile)} holdLabel={holdLabel}
            marked={marked === tile.key} tint={tints?.[at]} selected={selected?.has(tile.key)}
            onOpen={onOpen} onHold={onHold}
          />
        );
      })}
    </View>
  );
});
