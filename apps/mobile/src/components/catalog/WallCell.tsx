/** La case d'une affiche sur le mur. */
import { memo, useCallback } from "react";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { PosterCard } from "@/kit";
import { Placed } from "./Placed";
import { SelectMark } from "./SelectMark";
import { originOf, useAimTile } from "./tile";

export interface WallCellProps {
  tile: TitleTile;
  x: number;
  y: number;
  width: number;
  epoch: number;
  rating?: string;
  spoken?: string;
  holdLabel?: string;
  marked: boolean;
  tint?: string;
  /** `undefined` : pas de sélection en cours. */
  selected?: boolean;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
}

export const WallCell = memo(function WallCell({
  tile, x, y, width, epoch, rating, spoken, holdLabel, marked, tint, selected, onOpen, onHold,
}: WallCellProps) {
  const open = useCallback(() => onOpen(tile), [onOpen, tile]);
  const aimed = useAimTile();
  const aim = useCallback(() => aimed(tile), [aimed, tile]);
  const hold = useCallback(() => onHold?.(tile), [onHold, tile]);
  const choosing = selected !== undefined;
  return (
    <Placed x={x} y={y} epoch={epoch} style={{ width }}>
      <PosterCard
        bare width={width} title={tile.title} spoken={spoken} rating={rating} seen={tile.watched} progress={tile.progress}
        picture={tile.poster} origin={!choosing && !tile.onDemand ? originOf(tile) : undefined} marked={marked} tone={tint}
        onPressIn={choosing ? undefined : aim} onPress={open} onLongPress={onHold && !choosing ? hold : undefined} holdLabel={holdLabel}
      />
      {choosing ? <SelectMark on={selected} /> : null}
    </Placed>
  );
});
