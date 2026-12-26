import { useMemo, type ReactElement, type ReactNode } from "react";
import { View } from "react-native";

import { useContentWidth, useKitSize } from "../theme";
import { layoutGrid, type GridLayout, type GridSpec } from "./measures";

/** Les mesures d'une grille dans cette page. Pour une longue liste : `FlatList` avec `numColumns={columns}` et `key={columns}`. */
export function useGrid(spec?: GridSpec): GridLayout {
  const width = useContentWidth();
  const { pad } = useKitSize();
  const { columns, min, gap, rowGap } = spec ?? {};
  return useMemo(() => layoutGrid(width, pad, { columns, min, gap, rowGap }), [width, pad, columns, min, gap, rowGap]);
}

/** Une grille courte, posée d'un coup (genres, pastilles, quelques affiches). Au-delà d'une trentaine : `useGrid` et une liste. */
export function Grid<T>({ items, keyOf, render, ...spec }: GridSpec & { items: readonly T[]; keyOf: (item: T) => string; render: (item: T, cell: number) => ReactElement }): ReactNode {
  const { cell, gap, rowGap } = useGrid(spec);
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: gap, rowGap }}>
      {items.map((item) => <View key={keyOf(item)} style={{ width: cell }}>{render(item, cell)}</View>)}
    </View>
  );
}
