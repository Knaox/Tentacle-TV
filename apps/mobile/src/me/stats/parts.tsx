/** Les pièces communes des statistiques : une section, des barres, une rangée de titres. */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Progress, Title, Txt } from "@/kit";

export function Block({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <View style={st.block}>
      <Title size="section">{title}</Title>
      {note ? <Txt kind="note" tone="ink3" style={st.note}>{note}</Txt> : null}
      <View style={st.body}>{children}</View>
    </View>
  );
}

export interface Bar {
  key: string;
  label: string;
  /** De 0 à 1 : la longueur de la barre. */
  share: number;
  /** « 34 % », puis « 75 h ». */
  value: string;
  aside?: string;
}

/** Une barre par ligne, d'une seule couleur : la longueur dit tout, le nombre le précise. */
export const Bars = memo(function Bars({ items }: { items: readonly Bar[] }) {
  return (
    <View style={st.bars}>
      {items.map((item) => (
        <View key={item.key} accessible accessibilityLabel={[item.label, item.value, item.aside].filter(Boolean).join(", ")}>
          <View style={st.line}>
            <Txt kind="row" style={st.grow} lines={2}>{item.label}</Txt>
            <Txt kind="metaStrong" num>{item.value}</Txt>
            {item.aside ? <Txt kind="note" tone="ink3" num>{item.aside}</Txt> : null}
          </View>
          <Progress value={item.share} height={6} style={st.bar} />
        </View>
      ))}
    </View>
  );
});

const st = StyleSheet.create({
  block: { marginTop: 38 },
  note: { marginTop: 4, maxWidth: 560 },
  body: { marginTop: 14 },
  bars: { gap: 14 },
  line: { flexDirection: "row", alignItems: "baseline", gap: 10 },
  grow: { flex: 1 },
  bar: { marginTop: 7 },
});
