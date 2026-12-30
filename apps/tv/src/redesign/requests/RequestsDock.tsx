import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusTarget } from "../focus/FocusTarget";
import { useNavFrame } from "../nav/navFrame";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { RequestsPeek } from "./RequestsPeek";
import type { RequestsDockModel } from "./requestTypes";

/**
 * Les demandes en cours, dans le bloc du profil de la navigation — l'accessoire
 * du rail (`NavRailProps.accessory`), au-dessus du profil. Le dessin et le
 * focus d'une entrée : repliée, l'aperçu seul (`RequestsPeek`) ; ouverte, à
 * côté, « Mes demandes » et ce qu'il y a (« 3 demandes », « Rien en file
 * d'attente »). Focalisée, elle est blanche, texte noir. OK ouvre la liste.
 *
 * Clé de focus : `nav:Requests` — la barre s'ouvre quand elle l'a. Ce n'est
 * pas une page : elle ne s'organise pas (aucun appui long).
 */

const N = TV_STAGE.nav;

export const REQUESTS_DOCK_KEY = "nav:Requests";
/** La hauteur déclarée au rail : une entrée. */
export const REQUESTS_DOCK_HEIGHT = N.itemHeight;

export const RequestsDock = memo(function RequestsDock({ model, onSelect }: { model: RequestsDockModel; onSelect?: () => void }) {
  const { expanded, openness, itemWidth } = useNavFrame();
  const label = model.caption ? `${model.label}, ${model.caption}` : model.label;
  return (
    <FocusTarget focusKey={REQUESTS_DOCK_KEY} form="row" onPress={onSelect} accessibilityLabel={label}>
      {(focused) => <Body model={model} focused={focused} expanded={expanded} openness={openness} width={itemWidth} />}
    </FocusTarget>
  );
});

interface BodyProps {
  model: RequestsDockModel;
  focused: boolean;
  expanded: boolean;
  openness: SharedValue<number>;
  width: number;
}

function Body({ model, focused, expanded, openness, width }: BodyProps) {
  const { ink2, ink3 } = useSkin();
  const labelIn = useAnimatedStyle(() => ({ opacity: openness.value, transform: [{ translateX: -12 * (1 - openness.value) }] }));
  return (
    <View style={[styles.row, { width }, focused && styles.lit]}>
      <View style={styles.glyph}>
        <RequestsPeek model={model} dark={focused} />
      </View>
      {expanded ? (
        <Animated.View style={[styles.texts, labelIn]}>
          <Text style={[styles.label, { color: focused ? FOCUS_INK : ink2 }]} numberOfLines={1}>{model.label}</Text>
          {model.caption ? (
            <Text style={[styles.caption, { color: focused ? FOCUS_INK_SOFT : ink3 }]} numberOfLines={1}>{model.caption}</Text>
          ) : null}
        </Animated.View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  row: { height: N.itemHeight, flexDirection: "row", alignItems: "center", borderRadius: N.itemRadius },
  lit: { backgroundColor: FOCUS_WHITE },
  glyph: { width: N.itemHeight, height: N.itemHeight },
  texts: { flex: 1, marginLeft: 4, justifyContent: "center" },
  label: { ...fonts.text[600], fontSize: 28, lineHeight: 34 },
  caption: { ...fonts.text[500], fontSize: 22, lineHeight: 26, marginTop: -2 },
});
