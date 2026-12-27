/** Les lignes d'un menu : une icône, un nom, une coche si c'est un choix. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { haptic } from "@/utils/haptics";
import { Fade } from "../../components/Fade";
import { glassInks } from "../../components/glassInks";
import { Press } from "../../components/Press";
import { Divider } from "../../components/Rows";
import { Icon } from "../../icons/Icon";
import { Txt } from "../../text/Txt";
import { useSkin } from "../../theme";
import { MENU } from "./menuGeometry";
import type { MenuItem } from "./menuTypes";

interface MenuRowsProps {
  title?: string;
  items: readonly MenuItem[];
  onPick: (item: MenuItem) => void;
}

export const MenuRows = memo(function MenuRows({ title, items, onPick }: MenuRowsProps) {
  const inks = glassInks(useSkin().mode);
  return (
    <>
      {title ? <Txt kind="caption" tone={inks.word} accessibilityRole="header" lines={1} style={st.title}>{title}</Txt> : null}
      {items.map((item) => (
        <View key={item.key}>
          {item.apart ? <Divider style={st.apart} /> : null}
          <MenuRow item={item} onPick={onPick} />
        </View>
      ))}
    </>
  );
});

const MenuRow = memo(function MenuRow({ item, onPick }: { item: MenuItem; onPick: (item: MenuItem) => void }) {
  const { title, note, icon, left, on, danger, disabled } = item;
  const inks = glassInks(useSkin().mode);
  const tone = danger ? "bad" : "ink";
  return (
    <Press
      role={on === undefined ? "menuitem" : "radio"} label={note ? `${title}, ${note}` : title} state={on === undefined ? undefined : { checked: on }}
      disabled={disabled} pales={false} scale={0.98} onPress={() => { if (on === false) haptic("select"); onPick(item); }} style={st.row}
    >
      {left ?? (icon ? <Icon name={icon} size={20} tone={danger ? "bad" : inks.word} /> : null)}
      <View style={st.words}>
        <Fade disabled={disabled}><Txt kind="row" tone={tone} lines={2}>{title}</Txt></Fade>
        {note ? <Txt kind="cardNote" tone={inks.quiet} lines={1}>{note}</Txt> : null}
      </View>
      {on ? <Icon name="check-bold" size={16} tone="key" /> : null}
    </Press>
  );
});

const st = StyleSheet.create({
  title: { paddingHorizontal: 18, paddingTop: 10, paddingBottom: 4 },
  apart: { marginHorizontal: 18, marginVertical: 4 },
  row: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: MENU.row, paddingVertical: 7, paddingHorizontal: 18 },
  words: { flex: 1, minWidth: 0 },
});
