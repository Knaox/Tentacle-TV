/** Les lignes de Ma liste : trois ou trois mille, seules celles qui approchent de l'écran sont montées. */
import { memo, useMemo } from "react";
import { PixelRatio, View } from "react-native";
import type { SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallList } from "@tentacle-tv/core/generated/WallList";
import { useKitSize } from "@/kit";
import { Placed, useEpoch } from "@/components/catalog/Placed";
import { useRowWindow } from "@/components/catalog/useRowWindow";
import { TitleLine } from "./TitleLine";
import { useTints } from "./useTints";

interface TitleLinesProps {
  tiles: readonly TitleTile[];
  data: WallList;
  scrollY: SharedValue<number>;
  selected?: ReadonlySet<string>;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onRemove: (tile: TitleTile) => void;
}

/** Une ligne est aussi haute que son affiche ; un texte agrandi la grandit avec lui. */
const useLineHeight = (pad: boolean): number => Math.round((pad ? 126 : 106) * Math.min(1.25, Math.max(1, PixelRatio.getFontScale())));

export const TitleLines = memo(function TitleLines({ tiles, data, scrollY, selected, onOpen, onHold, onRemove }: TitleLinesProps) {
  const { pad, width } = useKitSize();
  const height = useLineHeight(pad);
  const window = useRowWindow({ scrollY, row: height, count: tiles.length });
  const epoch = useEpoch(String(width));
  // La liste montrée est celle du moteur, moins ce qu'on vient d'en retirer : chaque ligne retrouve la sienne par sa clé.
  const at = useMemo(() => new Map(data.tiles.map((tile, i) => [tile.key, i])), [data.tiles]);
  const near = useMemo(() => tiles.slice(window.from, window.to), [tiles, window.from, window.to]);
  const tints = useTints(pad ? near : NONE);
  return (
    <View onLayout={window.onLayout} style={{ height: tiles.length * height }}>
      {near.map((tile, i) => {
        const place = at.get(tile.key) ?? -1;
        return (
          <Placed key={tile.key} y={(window.from + i) * height} epoch={epoch} style={{ width: "100%" }}>
            <TitleLine
              tile={tile} row={data.rows[place]} match={data.matches[place]} tints={tile.poster ? tints.get(tile.poster) : undefined}
              height={height} first={window.from + i === 0} selected={selected?.has(tile.key)} onOpen={onOpen} onHold={onHold} onRemove={onRemove}
            />
          </Placed>
        );
      })}
    </View>
  );
});

const NONE: TitleTile[] = [];
