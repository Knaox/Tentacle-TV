import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { focusScale } from "../../render/focusScale";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import { KEYBOARD_WIDTH, KEY_GAP, KEY_SIZE, type SearchInputLabels } from "./searchViewModel";

/**
 * Le clavier en grille : A–Z puis 0–9, six touches par rangée, lisibles à
 * trois mètres ; dessous, espace, effacer et vider — plus le micro sur Android
 * TV seulement (tvOS refuse le micro aux apps : la dictée y passe par le
 * clavier système, cf. `SearchField`).
 *
 * Au focus, la touche devient blanche, encre noire ; sur Apple TV, elle
 * grandit un peu. Clés : `key:A`… `key:0`, `key:space`, `key:delete`,
 * `key:clear`, `key:mic`.
 */

const CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890".split("");
const ROWS = Array.from({ length: CHARS.length / 6 }, (_, i) => CHARS.slice(i * 6, i * 6 + 6));
const GROW = focusScale(1.06) - 1;

export interface SearchKeyboardProps {
  labels: Pick<SearchInputLabels, "space" | "delete" | "clear" | "clearKey" | "mic">;
  /** Android TV : la touche micro (la dictée de l'app). */
  withMic: boolean;
  /** Le micro écoute. */
  listening?: boolean;
  onKey?: (char: string) => void;
  onSpace?: () => void;
  onDelete?: () => void;
  onClear?: () => void;
  onMic?: () => void;
}

interface KeyProps {
  id: string;
  width?: number;
  label?: string;
  icon?: IconName;
  accessibilityLabel: string;
  active?: boolean;
  onPress?: () => void;
}

function KeyFace({ focused, width, label, icon, active }: { focused: boolean; width: number } & Pick<KeyProps, "label" | "icon" | "active">) {
  const skin = useSkin();
  const p = useFocusProgress(focused, 160);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + GROW * p.value }] }));
  const whiteLayer = useAnimatedStyle(() => ({ opacity: p.value }));
  const content = (color: string) => (
    <View style={styles.center}>
      {icon ? <Icon name={icon} size={30} color={color} /> : null}
      {label ? <Text style={[label.length > 1 ? styles.word : styles.char, { color }]} numberOfLines={1}>{label}</Text> : null}
    </View>
  );
  return (
    <Animated.View style={[{ width, height: KEY_SIZE }, lift]}>
      <View style={[StyleSheet.absoluteFill, styles.shape, { backgroundColor: active ? skin.soft : skin.fill }]} />
      {content(active ? skin.key : skin.ink)}
      <Animated.View style={[StyleSheet.absoluteFill, styles.shape, styles.white, whiteLayer]}>{content(colors.ctaFg)}</Animated.View>
    </Animated.View>
  );
}

function Key({ id, width = KEY_SIZE, label, icon, accessibilityLabel, active, onPress }: KeyProps) {
  return (
    <FocusTarget focusKey={`key:${id}`} onPress={onPress} accessibilityLabel={accessibilityLabel}>
      {(focused) => <KeyFace focused={focused} width={width} label={label} icon={icon} active={active} />}
    </FocusTarget>
  );
}

export const SearchKeyboard = memo(function SearchKeyboard({
  labels,
  withMic,
  listening,
  onKey,
  onSpace,
  onDelete,
  onClear,
  onMic,
}: SearchKeyboardProps) {
  // La rangée du bas : l'espace prend le reste de la largeur.
  const small = withMic ? 84 : 100;
  const count = withMic ? 3 : 2;
  const space = KEYBOARD_WIDTH - count * (small + KEY_GAP);
  return (
    <View style={styles.keyboard}>
      {ROWS.map((row) => (
        <View key={row[0]} style={styles.row}>
          {row.map((char) => (
            <Key key={char} id={char} label={char} accessibilityLabel={char} onPress={onKey ? () => onKey(char.toLowerCase()) : undefined} />
          ))}
        </View>
      ))}
      <View style={styles.row}>
        <Key id="space" width={space} label={labels.space} accessibilityLabel={labels.space} onPress={onSpace} />
        <Key id="delete" width={small} icon="backspace" accessibilityLabel={labels.delete} onPress={onDelete} />
        <Key id="clear" width={small} label={labels.clearKey} accessibilityLabel={labels.clear} onPress={onClear} />
        {withMic ? <Key id="mic" width={small} icon="mic" accessibilityLabel={labels.mic} active={listening} onPress={onMic} /> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  keyboard: { width: KEYBOARD_WIDTH, gap: KEY_GAP },
  row: { flexDirection: "row", gap: KEY_GAP },
  center: { flex: 1, flexDirection: "row", alignItems: "center", justifyContent: "center" },
  shape: { borderRadius: 18 },
  white: { backgroundColor: colors.ctaBg },
  char: { ...fonts.text[650], fontSize: 28 },
  word: { ...fonts.text[650], fontSize: 24 },
});
