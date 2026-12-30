import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { READY_THEMES, readyThemeOf, TV_STAGE, type ReadyTheme, type Skin } from "@tentacle-tv/theme";
import { settingsThemeKey } from "@tentacle-tv/tv-core";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE, skinColors } from "../../skin/skin";
import { useSkin, useThemeChoice } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * « Votre thème » : les huit vignettes de l'artefact (`.thm`), dans son ordre,
 * chacune dans SES couleurs — sa page, un bouton, une ligne. Celui qu'on porte
 * garde un fond léger ; celui qui a le focus devient blanc. Un thème venu d'un
 * code (bureau, mobile) n'en coche aucune.
 *
 * Clés : `settings:theme:<id>`.
 */
export const ThemePicker = memo(function ThemePicker({ onSelect }: { onSelect?: (theme: Skin) => void }) {
  const worn = readyThemeOf(useThemeChoice().theme)?.id;
  return (
    <View style={styles.row}>
      {READY_THEMES.map((theme) => <ThemeTile key={theme.id} theme={theme} worn={theme.id === worn} onSelect={onSelect} />)}
    </View>
  );
});

const ThemeTile = memo(function ThemeTile({ theme, worn, onSelect }: { theme: ReadyTheme; worn: boolean; onSelect?: (theme: Skin) => void }) {
  const { t } = useTranslation("mue");
  const name = t(`theme.${theme.id}`);
  return (
    <FocusTarget focusKey={settingsThemeKey(theme.id)} accessibilityLabel={name} onPress={onSelect ? () => onSelect(theme.skin) : undefined}>
      {(focused) => <Body theme={theme} name={name} worn={worn} focused={focused} />}
    </FocusTarget>
  );
});

const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

function Body({ theme, name, worn, focused }: { theme: ReadyTheme; name: string; worn: boolean; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  // Les couleurs de CE thème, quel que soit celui qu'on porte : une constante, pas la peau de la page.
  const own = skinColors(theme.skin, theme.skin);
  return (
    <Animated.View style={[styles.tile, { backgroundColor: focused ? FOCUS_WHITE : worn ? skin.fill2 : undefined }, lift]}>
      {/* Le dégradé s'arrondit SEUL, son contenu posé par-dessus : rogner des enfants coûterait une passe par vignette. */}
      <View style={styles.page}>
        <LinearGradient colors={[own.bg3, own.bg]} style={[StyleSheet.absoluteFill, styles.pageRound]} />
        <View style={[styles.button, { backgroundColor: own.key }]} />
        <View style={[styles.line, { backgroundColor: own.fill2 }]} />
      </View>
      <Text style={[styles.name, { color: focused ? FOCUS_INK : skin.ink }]} numberOfLines={1}>{name}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", gap: 12, paddingHorizontal: 10, marginBottom: 18 },
  tile: { width: 132, borderRadius: 24, borderCurve: "circular", padding: 10 },
  page: { height: 96, padding: 16 },
  pageRound: { borderRadius: 16, borderCurve: "circular" },
  button: { height: 20, width: "66%", borderRadius: 10 },
  line: { height: 8, width: "90%", borderRadius: 4, marginTop: 10 },
  name: { ...fonts.semibold, fontSize: 22, lineHeight: 30, height: 39.24, paddingTop: 8, textAlign: "center" },
});
