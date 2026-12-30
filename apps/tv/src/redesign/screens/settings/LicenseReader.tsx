import { memo } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { settingsLicenseBlockKey } from "@tentacle-tv/tv-core";
import { FocusTarget } from "../../focus/FocusTarget";
import { GlassSurface } from "../../glass/GlassSurface";
import { MOTION_ENABLED } from "../../motion/motion";
import { OVERLAY_VEIL } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import type { LicenseReaderModel } from "./settingsTypes";

/**
 * Le lecteur d'un document de licence, en surimpression : la matière du volet
 * (`panel/SidePanel`), en plus large — des lignes de code et des paragraphes
 * longs —, le titre, et le texte en BLOCS de paragraphes (shared
 * `splitLicenseText`). Chaque bloc est une cible de focus sans action : HAUT
 * / BAS passent de bloc en bloc et le défilement suit. Le bloc qui a le focus
 * s'éclaire à peine — on lit, on n'agit pas.
 *
 * Aucune décision de focus : l'intégration ouvre sur le premier bloc, garde
 * le focus dans la feuille et la ferme au Retour.
 */
export const LicenseReader = memo(function LicenseReader({ reader }: { reader: LicenseReaderModel }) {
  const skin = useSkin();
  return (
    <Animated.View entering={MOTION_ENABLED ? FadeIn.duration(220) : undefined} style={StyleSheet.absoluteFill}>
      <View style={[StyleSheet.absoluteFill, styles.veil]} pointerEvents="none" />
      <GlassSurface radius={44} tone="strong" style={styles.sheet}>
        <Text style={[text.d2, styles.title, { color: skin.ink }]} numberOfLines={1}>{reader.title}</Text>
        <ScrollView style={styles.list} contentContainerStyle={styles.listContent} showsVerticalScrollIndicator={false}>
          {reader.blocks.map((block, index) => (
            <FocusTarget key={index} focusKey={settingsLicenseBlockKey(index)} form="row" accessibilityLabel={block.slice(0, 120)}>
              {(focused) => (
                <View style={[styles.block, focused && { backgroundColor: skin.fill }]}>
                  <Text style={[styles.text, { color: focused ? skin.ink : skin.ink2 }]}>{block}</Text>
                </View>
              )}
            </FocusTarget>
          ))}
        </ScrollView>
      </GlassSurface>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  veil: { backgroundColor: OVERLAY_VEIL },
  sheet: { position: "absolute", top: 24, bottom: 24, right: 24, width: 1240, overflow: "hidden" },
  title: { marginHorizontal: 56, marginTop: 44, marginBottom: 20 },
  list: { flex: 1 },
  listContent: { paddingHorizontal: 32, paddingBottom: 60, gap: 4 },
  block: { borderRadius: 20, paddingHorizontal: 24, paddingVertical: 16 },
  text: { ...fonts.medium, fontSize: 24, lineHeight: 34 },
});
