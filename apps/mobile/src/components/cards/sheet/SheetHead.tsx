import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Picture, Title, Txt } from "@/kit";

interface SheetHeadProps {
  title: string;
  note?: string;
  poster?: string | null;
  /** Sous la note : une étiquette (« Demandé »). */
  children?: ReactNode;
}

/** Le haut de la feuille : l'affiche, le titre, ce qu'on tient. Un titre très long garde l'affiche à sa taille. */
export const SheetHead = memo(function SheetHead({ title, note, poster, children }: SheetHeadProps) {
  return (
    <View style={st.head}>
      <Picture source={poster ?? null} shape="poster" radius={12} name={title} style={st.poster} />
      <View style={st.words}>
        <Title size="card" lines={4}>{title}</Title>
        {note ? <Txt kind="note" tone="ink3" lines={2} style={st.note}>{note}</Txt> : null}
        {children}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "flex-end", gap: 16, marginBottom: 18 },
  poster: { width: 92 },
  words: { flex: 1, minWidth: 0, gap: 6 },
  note: { marginTop: 0 },
});
