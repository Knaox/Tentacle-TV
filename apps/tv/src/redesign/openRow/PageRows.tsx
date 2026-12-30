import { Fragment, useEffect, useState, type ReactNode } from "react";
import { View } from "react-native";
import { inRowWindow, rowWindowAt } from "@tentacle-tv/tv-core";
import { useForcedFocusKey } from "../focus/focusPreview";
import { useSectionRanks } from "./pageSections";

/**
 * Les rangées d'une page, montées PRÈS du focus seulement (tv-core
 * `render/rowWindow`) : une rangée lointaine garde sa place, vide, à sa hauteur.
 * Une page de vingt rangées n'en porte jamais plus de neuf — autant d'affiches
 * décodées en moins.
 *
 * `firstRank` : le rang de la première rangée parmi les sections de la page (la
 * scène, la glissière du temps passent avant). `limit` : ce que l'arrivée de la
 * page a déjà libéré (`useRowsAfterScene`).
 */
export interface PageRowsProps<T extends { key: string }> {
  rows: readonly T[];
  firstRank: number;
  limit: number;
  heightOf: (row: T) => number;
  render: (row: T, rank: number, index: number) => ReactNode;
}

export function PageRows<T extends { key: string }>({ rows, firstRank, limit, heightOf, render }: PageRowsProps<T>) {
  const total = rows.length;
  const forced = useForcedFocusKey();
  const ranks = useSectionRanks();
  const [followed, setWindow] = useState(() => rowWindowAt(null, -1, total));
  useEffect(() => ranks?.((rank) => setWindow((before) => rowWindowAt(before, rank - firstRank, total))), [ranks, firstRank, total]);
  // Au banc, le focus figé peut viser une rangée lointaine, et change sans que la page se remonte.
  const aimed = forced ? rows.findIndex((row) => forced.startsWith(`${row.key}:`)) : -1;
  const window = aimed < 0 ? followed : rowWindowAt(null, aimed, total);
  // Des rangées arrivées après l'ouverture de la page : la fenêtre s'y étend sans attendre le focus.
  const shown = window.end < Math.min(total - 1, 2) ? rowWindowAt(window, -1, total) : window;
  return (
    <>
      {rows.map((row, index) =>
        index < limit && inRowWindow(shown, index) ? (
          <Fragment key={row.key}>{render(row, firstRank + index, index)}</Fragment>
        ) : (
          <View key={row.key} style={{ height: heightOf(row) }} />
        ),
      )}
    </>
  );
}
