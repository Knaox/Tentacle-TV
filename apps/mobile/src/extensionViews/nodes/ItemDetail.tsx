/** Le détail d'un élément (les saisons d'une demande) : replié sous lui, une ligne l'ouvre. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Press, Txt } from "@/kit";
import { useFold } from "../act/ViewScope";
import type { ViewListItem } from "../types";
import { Nodes } from "./Nodes";

export const ItemDetail = memo(function ItemDetail({ item, at }: { item: ViewListItem; at: string }) {
  const { t } = useTranslation("extensionViews");
  const [open, toggle] = useFold(at, false);
  const label = open ? t("readLess") : t("total", { count: item.detail.length });
  return (
    <View>
      <Press label={`${label}, ${item.title}`} state={{ expanded: open }} onPress={toggle} style={st.head}>
        <Txt kind="note" tone="key">{label}</Txt>
        <Icon name={open ? "caret_up-regular" : "caret_down-regular"} size={14} tone="key" />
      </Press>
      {open ? <View style={st.body}><Nodes nodes={item.detail} at={`${at}.d`} dense /></View> : null}
    </View>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 6, minHeight: 44, alignSelf: "flex-start" },
  body: { paddingBottom: 8 },
});
