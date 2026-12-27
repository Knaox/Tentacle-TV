/**
 * Un tableau. Sur tablette, ses colonnes ; sur un téléphone, une ligne par rangée : la première colonne la nomme, les autres
 * se lisent dessous avec le nom de leur colonne. Rien à faire glisser de côté, rien de coupé.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { ExtViewCell } from "@tentacle-tv/core/generated/ExtViewCell";
import { Divider, Icon, Panel, Press, Tag, Txt, useKitSize } from "@/kit";
import { iconOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import type { NodeOf } from "../types";
import { ActionButtons } from "./ActionButton";
import { EmptyBlock } from "./blocks";
import { Control } from "./LineControls";

type TableRow = NodeOf<"table">["rows"][number];

export const TableNode = memo(function TableNode({ node, at }: { node: NodeOf<"table">; at: string }) {
  const { pad } = useKitSize();
  const { columns, rows, empty } = node;
  if (rows.length === 0) return empty ? <EmptyBlock empty={empty} at={at} /> : null;
  return (
    <Panel loose style={st.panel}>
      {pad ? <View style={st.row}>{columns.map((column) => <Txt key={column.key} kind="caption" tone="ink3" style={[st.cell, column.align === "end" && st.end]}>{column.label}</Txt>)}</View> : null}
      {rows.map((row, rank) => (
        <View key={row.id}>
          {rank > 0 || pad ? <Divider /> : null}
          {pad ? <WideRow row={row} columns={columns} at={`${at}/${row.id}`} /> : <TallRow row={row} columns={columns} at={`${at}/${row.id}`} />}
        </View>
      ))}
    </Panel>
  );
});

interface TableRowProps { row: TableRow; columns: NodeOf<"table">["columns"]; at: string }

function Opens({ row, at, children }: { row: TableRow; at: string; children: React.ReactNode }) {
  const { act } = useViewScope();
  const { open } = row;
  if (!open) return <>{children}</>;
  return <Press label={row.cells.map((cell) => cell.text ?? cell.badge?.label).filter(Boolean).join(", ")} scale={0.985} onPress={() => act(open, { at })}>{children}</Press>;
}

function WideRow({ row, columns, at }: TableRowProps) {
  return (
    <Opens row={row} at={at}>
      <View style={st.row}>
        {row.cells.map((cell, rank) => <View key={rank} style={[st.cell, columns[rank]?.align === "end" && st.cellEnd]}><Cell cell={cell} at={at} strong={rank === 0} /></View>)}
        <ActionButtons actions={row.actions} at={at} />
      </View>
    </Opens>
  );
}

function TallRow({ row, columns, at }: TableRowProps) {
  const [first, ...others] = row.cells;
  return (
    <View style={st.tall}>
      <Opens row={row} at={at}>
        <View style={st.lead}>
          <View style={st.grow}>{first ? <Cell cell={first} at={at} strong /> : null}</View>
          {row.open ? <Icon name="caret_right-bold" size={13} tone="ink3" /> : null}
        </View>
      </Opens>
      {others.map((cell, rank) => (
        <View key={rank} style={st.pair}>
          <Txt kind="note" tone="ink3" style={st.grow}>{columns[rank + 1]?.label ?? ""}</Txt>
          <Cell cell={cell} at={at} />
        </View>
      ))}
      <ActionButtons actions={row.actions} at={at} style={st.actions} />
    </View>
  );
}

function Cell({ cell, at, strong }: { cell: ExtViewCell; at: string; strong?: boolean }) {
  if (cell.control) return <Control field={cell.control} at={at} bare />;
  if (cell.badge) return <View><Tag tone={TAG_TONE[cell.badge.tone]} icon={iconOf(cell.badge.icon)}>{cell.badge.label}</Tag></View>;
  return <Txt kind={strong ? "row" : "note"} tone={strong ? "ink" : "ink2"}>{cell.text ?? ""}</Txt>;
}

const st = StyleSheet.create({
  panel: { paddingVertical: 8 },
  row: { flexDirection: "row", alignItems: "center", gap: 16, minHeight: 52, paddingVertical: 8 },
  cell: { flex: 1, minWidth: 0 },
  end: { textAlign: "right" },
  cellEnd: { alignItems: "flex-end" },
  tall: { paddingVertical: 14, gap: 6 },
  lead: { flexDirection: "row", alignItems: "center", gap: 10, minHeight: 30 },
  pair: { flexDirection: "row", alignItems: "center", gap: 16, minHeight: 28 },
  grow: { flex: 1, minWidth: 0 },
  actions: { marginTop: 8 },
});
