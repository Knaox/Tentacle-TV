/** LES COLLECTIONS d'une vue : une rangée, une grille, des lignes, un mur d'affiches ; leur sélection et leur suite. */
import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Rail, useGrid, useKitSize } from "@/kit";
import type { NodeOf, ViewGridItem, ViewListItem } from "../types";
import { useViewScope } from "../act/ViewScope";
import { ViewCard } from "../pieces/ViewCard";
import { usePane } from "../view/paneStore";
import { useNear } from "../view/scrollSteps";
import { EmptyBlock } from "./blocks";
import { LineRow } from "./LineRow";
import { MoreFoot } from "./MoreFoot";
import { SelectionHead } from "./Selection";
import { TileRail } from "./tiles";
import { WallItem } from "./WallItem";

const idOf = (item: { id: string }) => item.id;

function useAll<T extends ViewGridItem | ViewListItem>(at: string, items: readonly T[], next: NodeOf<"grid">["more"]) {
  const { pane } = useViewScope();
  const pages = usePane(pane, (now) => now.more[at]);
  const all = useMemo(() => (pages && pages.items.length > 0 ? [...items, ...(pages.items as T[])] : (items as T[])), [items, pages]);
  return { all, next: pages && pages.next !== undefined ? pages.next : next, loading: pages?.loading ?? false };
}

const CARD = { poster: { phone: 122, pad: 150 }, landscape: { phone: 236, pad: 290 }, square: { phone: 122, pad: 150 }, round: { phone: 92, pad: 112 } } as const;

export const GridNode = memo(function GridNode({ node, at }: { node: NodeOf<"grid">; at: string }) {
  const { pad } = useKitSize();
  const { layout, row, items, empty, select } = node;
  const { all, next, loading } = useAll(at, items, node.more);
  const width = CARD[layout][pad ? "pad" : "phone"];
  const render = useCallback((item: ViewGridItem) => <ViewCard item={item} at={at} layout={layout} width={width} />, [at, layout, width]);
  if (all.length === 0) return empty ? <EmptyBlock empty={empty} at={at} /> : null;
  // Des cases sans une seule image (des genres) : des tuiles à leur nom, pas des carrés vides.
  if (all.every(({ image }) => !image) && layout !== "round" && layout !== "poster") return <TileRail items={all} at={at} row={row} />;
  if (row) return <Rail items={all} keyOf={idOf} render={render} itemWidth={width} gap={layout === "round" ? 16 : undefined} />;
  return (
    <View>
      <SelectionHead select={select} at={at} items={all} />
      <Cells items={all} at={at} columns={layout === "landscape" ? 2 : 3} min={layout === "landscape" ? 250 : 130} render={(item, cell) => <ViewCard item={item} at={at} layout={layout} width={cell} />} />
      <MoreFoot next={next} loading={loading} at={at} kind="grid" />
    </View>
  );
});

export const ListNode = memo(function ListNode({ node, at }: { node: NodeOf<"list">; at: string }) {
  const { wide } = useKitSize();
  const { items, empty, select, thumb, look } = node;
  const { all, next, loading } = useAll(at, items, node.more);
  if (all.length === 0) return empty ? <EmptyBlock empty={empty} at={at} /> : null;
  const wall = look === "wall";
  // Une liste à images garde la place de chacune : une ligne sans image a quand même son cadre.
  const framed = all.some(({ image }) => image !== null);
  return (
    <View>
      <SelectionHead select={select} at={at} items={all} />
      {wall
        ? <Cells items={all} at={at} columns={2} min={180} gap={12} rowGap={22} render={(item, cell) => <WallItem item={item} at={at} width={cell} />} />
        : <Cells items={all} at={at} columns={1} padColumns={wide && thumb !== "square" ? 2 : 1} rowGap={2} gap={28} render={(item) => <LineRow item={item} at={at} thumb={thumb} framed={framed} />} />}
      <MoreFoot next={next} loading={loading} at={at} kind="list" />
    </View>
  );
});

interface CellsProps<T> {
  items: readonly T[];
  at: string;
  columns: number;
  /** Sur tablette : autant de cases de cette largeur qu'il en tient ; ou un nombre fixé. */
  min?: number;
  padColumns?: number;
  gap?: number;
  rowGap?: number;
  render: (item: T, cell: number) => React.ReactNode;
}

/** Une douzaine de cases par bloc : assez pour un écran, assez peu pour se démonter loin de lui. */
const BLOCK = 12;

function Cells<T extends { id: string }>({ items, at, columns, min, padColumns, gap, rowGap = 16, render }: CellsProps<T>) {
  const { pad } = useKitSize();
  const fixed = pad && padColumns !== undefined;
  const grid = useGrid({ columns: fixed ? padColumns : columns, min: fixed ? 10_000 : min, gap, rowGap });
  const per = Math.max(grid.columns, Math.floor(BLOCK / grid.columns) * grid.columns);
  const blocks = useMemo(() => {
    const out: T[][] = [];
    for (let from = 0; from < items.length; from += per) out.push(items.slice(from, from + per));
    return out;
  }, [items, per]);
  return (
    <View style={{ gap: rowGap }}>
      {blocks.map((block, rank) => (
        <NearBlock key={`${at}:${rank}`} first={rank === 0}>
          <View style={[st.cells, { columnGap: grid.gap, rowGap }]}>
            {block.map((item) => <View key={item.id} style={{ width: grid.cell }}>{render(item, grid.cell)}</View>)}
          </View>
        </NearBlock>
      ))}
    </View>
  );
}

/** Loin de l'écran, un bloc n'est qu'une cale de sa hauteur : une longue liste ne garde pas toutes ses images. */
function NearBlock({ first, children }: { first: boolean; children: React.ReactNode }) {
  const { near, ref, check } = useNear(first);
  const [tall, setTall] = useState(320);
  return (
    <View ref={ref} collapsable={false} style={near ? undefined : { height: tall }} onLayout={(event) => { if (near) setTall(event.nativeEvent.layout.height); else check(); }}>
      {near ? children : null}
    </View>
  );
}

const st = StyleSheet.create({ cells: { flexDirection: "row", flexWrap: "wrap" } });
