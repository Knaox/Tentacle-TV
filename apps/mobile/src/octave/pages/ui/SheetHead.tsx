/** L'en-tête d'une feuille d'Octave : de quoi elle parle. Sa pochette, son nom, ce qui le précise. */
import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Title, Txt } from "@/kit";

export function SheetHead({ art, title, note }: { art?: ReactNode; title: string; note?: string }) {
  return (
    <View style={st.head}>
      {art}
      <View style={st.words}>
        <Title size={art ? "item" : "card"} lines={2}>{title}</Title>
        {note ? <Txt kind="note" tone="ink2" lines={2} style={st.note}>{note}</Txt> : null}
      </View>
    </View>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 14, marginBottom: 12 },
  words: { flex: 1, minWidth: 0 },
  note: { marginTop: 4 },
});
