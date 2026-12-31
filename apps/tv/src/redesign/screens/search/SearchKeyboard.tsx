import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { KEYBOARD_WIDTH, KEY_GAP, KEY_SIZE, type SearchInputLabels } from "./searchViewModel";

/**
 * Le clavier en grille (artefact « Mue TV », `.keys`) : A–Z puis 0–9, six
 * touches par rangée ; dessous, trois touches égales, espace, effacer et vider.
 * La touche micro ne paraît que là où l'app sait écouter (Android TV) : sur
 * Apple TV, c'est le système qui dicte, au micro de la télécommande.
 *
 * Au focus, la touche devient blanche, encre noire ; sur Apple TV, elle
 * grandit un peu. Clés : `key:A`… `key:0`, `key:space`, `key:delete`,
 * `key:clear`, `key:mic`.
 */

const CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890".split("");
const ROWS = Array.from({ length: CHARS.length / 6 }, (_, i) => CHARS.slice(i * 6, i * 6 + 6));
const GROW = focusScale(1.06) - 1;
/** Le corps des lettres et celui des mots ; un pictogramme en fait 1,2 fois autant. */
const WORD = 24;

export interface SearchKeyboardProps {
  labels: Pick<SearchInputLabels, "space" | "delete" | "clear" | "clearKey" | "mic">;
  /** L'app écoute elle-même : sa touche micro. */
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
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + GROW * p.value) * pressScale(press ? press.value : 0) }] }));
  const color = focused ? FOCUS_INK : active ? skin.key : skin.ink;
  const ground = focused ? FOCUS_WHITE : active ? skin.soft : skin.fill;
  return (
    <Animated.View style={[styles.key, { width, backgroundColor: ground }, lift]}>
      {icon ? <Icon name={icon} size={WORD * 1.2} color={color} /> : null}
      {label ? <Text style={[label.length > 1 ? styles.word : styles.char, { color }]} numberOfLines={1}>{label}</Text> : null}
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
  const count = withMic ? 4 : 3;
  const width = (KEYBOARD_WIDTH - KEY_GAP * (count - 1)) / count;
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
        <Key id="space" width={width} label={labels.space} accessibilityLabel={labels.space} onPress={onSpace} />
        <Key id="delete" width={width} icon="backspace" accessibilityLabel={labels.delete} onPress={onDelete} />
        <Key id="clear" width={width} label={labels.clearKey} accessibilityLabel={labels.clear} onPress={onClear} />
        {withMic ? <Key id="mic" width={width} icon="mic" accessibilityLabel={labels.mic} active={listening} onPress={onMic} /> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  keyboard: { width: KEYBOARD_WIDTH, gap: KEY_GAP },
  row: { flexDirection: "row", gap: KEY_GAP },
  key: { height: KEY_SIZE, borderRadius: 18, borderCurve: "circular", alignItems: "center", justifyContent: "center", paddingLeft: 1 },
  char: { ...fonts.text[650], fontSize: 28 },
  word: { ...fonts.text[650], fontSize: WORD },
});
