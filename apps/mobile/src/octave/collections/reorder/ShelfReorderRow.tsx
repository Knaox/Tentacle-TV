/** Octave mobile — une ligne du mode « Réordonner » : l'image, le nom, et la poignée, la seule zone qui glisse. */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Txt } from "@/kit";
import type { ReorderSlot } from "../../reorder/ReorderList";

export const SHELF_REORDER_ROW_HEIGHT = 64;

export const ShelfReorderRow = memo(function ShelfReorderRow({ name, subtitle, art, slot }: { name: string; subtitle: string | null; art: ReactNode; slot: ReorderSlot }) {
  const { t } = useTranslation("musicFavorites");
  return (
    <View style={st.row}>
      {art}
      <View style={st.words}>
        <Txt kind="row" lines={1}>{name}</Txt>
        {subtitle ? <Txt kind="cardNote" tone="ink3" lines={1}>{subtitle}</Txt> : null}
      </View>
      <View
        {...slot.handle} accessible accessibilityRole="adjustable" accessibilityLabel={t("reorder.handle", { name })}
        accessibilityActions={[{ name: "increment", label: t("reorder.moveUp", { name }) }, { name: "decrement", label: t("reorder.moveDown", { name }) }]}
        onAccessibilityAction={(event) => slot.onStep(event.nativeEvent.actionName === "increment" ? -1 : 1)} style={st.handle}
      >
        <Icon name="dots_six_vertical-regular" size={22} tone={slot.lifted ? "key" : "ink3"} />
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  row: { height: SHELF_REORDER_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 13 },
  words: { flex: 1, minWidth: 0, gap: 2 },
  handle: { width: 48, height: SHELF_REORDER_ROW_HEIGHT, marginRight: -10, alignItems: "center", justifyContent: "center" },
});
