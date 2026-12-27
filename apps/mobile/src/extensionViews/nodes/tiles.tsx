/** Des entrées : les gestes d'une vue en tuiles qui se partagent la largeur, et des noms sans image (des genres). */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Grid, Icon, Press, Rail, Title, useSkin } from "@/kit";
import { actionIcon } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import type { ViewAction, ViewGridItem } from "../types";

const TILE = 62;

export const ActionTiles = memo(function ActionTiles({ items, at }: { items: readonly ViewAction[]; at: string }) {
  return <Grid items={items} keyOf={idOf} columns={2} min={210} gap={10} rowGap={10} render={(action) => <Tile action={action} at={at} />} />;
});
const idOf = (one: { id: string }) => one.id;

function Tile({ action, at }: { action: ViewAction; at: string }) {
  const { styles } = useSkin();
  const { act } = useViewScope();
  const icon = actionIcon(action);
  return (
    <Press label={action.label} disabled={action.disabled} onPress={() => act(action, { at })}>
      <Animated.View style={[st.tile, styles.fill.bg1]}>
        {icon ? <Icon name={icon} size={22} tone="key" /> : null}
        <Title size="item" lines={2} style={st.word}>{action.label}</Title>
      </Animated.View>
    </Press>
  );
}

export const TileRail = memo(function TileRail({ items, at, row }: { items: readonly ViewGridItem[]; at: string; row: boolean }) {
  if (!row) return <Grid items={items} keyOf={idOf} columns={2} min={170} gap={10} rowGap={10} render={(item) => <NameTile item={item} at={at} />} />;
  return <Rail items={items} keyOf={idOf} gap={8} render={(item) => <NameTile item={item} at={at} />} />;
});

function NameTile({ item, at }: { item: ViewGridItem; at: string }) {
  const { styles } = useSkin();
  const { act } = useViewScope();
  const { open } = item;
  const body = <Animated.View style={[st.name, styles.fill.bg1]}><Title size="item" lines={1}>{item.title}</Title></Animated.View>;
  return open ? <Press label={item.title} onPress={() => act(open, { at: `${at}/${item.id}` })}>{body}</Press> : <View>{body}</View>;
}

const st = StyleSheet.create({
  tile: { minHeight: TILE, flexDirection: "row", alignItems: "center", gap: 13, paddingHorizontal: 18, paddingVertical: 10, borderRadius: 20 },
  word: { flex: 1 },
  name: { minHeight: 56, justifyContent: "center", paddingHorizontal: 20, borderRadius: 18 },
});
