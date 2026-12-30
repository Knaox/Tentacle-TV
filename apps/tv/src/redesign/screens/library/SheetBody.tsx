import { memo, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { SIDE_PANEL, SidePanel } from "../../panel/SidePanel";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";

/**
 * Le contenu d'un volet de la bibliothèque : son titre, sa précision, puis ses
 * lignes. Trop longue pour le volet, la liste glisse d'un seul bloc, titre
 * compris, jusqu'aux bords du volet (artefact « Mue TV », `.volet .vb`).
 */
export const SheetBody = memo(function SheetBody({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  const { ink, ink3 } = useSkin();
  return (
    <SidePanel>
      <ScrollView style={styles.scroll} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
        <View style={styles.header}>
          <Text style={[text.d2, { color: ink }]} numberOfLines={2}>{title}</Text>
          {note ? <Text style={[styles.note, { color: ink3 }]}>{note}</Text> : null}
        </View>
        {children}
      </ScrollView>
    </SidePanel>
  );
});

const styles = StyleSheet.create({
  // Jusqu'aux bords du volet : ses marges passent dans le contenu.
  scroll: { flex: 1, marginTop: -SIDE_PANEL.padTop, marginBottom: -SIDE_PANEL.padBottom, marginHorizontal: -SIDE_PANEL.padX },
  content: { paddingTop: SIDE_PANEL.padTop, paddingBottom: SIDE_PANEL.padBottom, paddingHorizontal: SIDE_PANEL.padX },
  // Les cotes de l'en-tête de `SidePanel`, au point près : il défile ici avec la liste, il ne peut pas être le sien.
  header: { paddingHorizontal: 20, marginTop: -1, marginBottom: 27.25 },
  note: { ...fonts.medium, fontSize: 25, lineHeight: 35, marginTop: 9 },
});
