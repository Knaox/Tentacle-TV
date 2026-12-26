import { forwardRef, useState } from "react";
import { StyleSheet, TextInput, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { GiantTitle, useSkin } from "@/kit";
import { spelled } from "@/quickConnect/codeShape";

interface CodeCellsProps {
  value: string;
  length: number;
  onChange: (text: string) => void;
  editable: boolean;
  wrong: boolean;
}

/**
 * Les cases d'un code : UN champ, invisible au-dessus d'elles. On tape, on corrige et on colle comme dans n'importe quel
 * champ ; les cases ne font que montrer. Celle qui attend le prochain caractère est cerclée.
 */
export const CodeCells = forwardRef<TextInput, CodeCellsProps>(function CodeCells({ value, length, onChange, editable, wrong }, ref) {
  const { t } = useTranslation("pairing");
  const [focused, setFocused] = useState(false);
  const next = Math.min(value.length, length - 1);
  return (
    <View style={st.cells}>
      {Array.from({ length }, (_, i) => <Cell key={i} sign={value[i]} here={focused && editable && i === next} wrong={wrong} />)}
      <TextInput
        ref={ref} value={value} onChangeText={onChange} editable={editable} onFocus={() => setFocused(true)} onBlur={() => setFocused(false)}
        autoCapitalize="characters" autoCorrect={false} spellCheck={false} autoComplete="off" textContentType="none" keyboardType="ascii-capable"
        caretHidden contextMenuHidden={false} selectionColor="transparent" style={st.field} allowFontScaling={false}
        accessibilityLabel={t("enterTVCode")} accessibilityValue={{ text: spelled(value) }}
      />
    </View>
  );
});

function Cell({ sign, here, wrong }: { sign: string | undefined; here: boolean; wrong: boolean }) {
  const { styles } = useSkin();
  const [width, setWidth] = useState(0);
  const edge = wrong ? styles.edge.bad : here ? styles.edge.key : null;
  return (
    <View style={st.cell} pointerEvents="none" onLayout={(event) => setWidth(event.nativeEvent.layout.width)} accessible={false} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden>
      <Animated.View key={`${here}${wrong}`} style={[StyleSheet.absoluteFill, st.box, edge && st.ringed, here && !wrong ? styles.fill.soft : styles.fill.bg1, edge]} />
      {sign && width > 0 ? <GiantTitle size="page" max={54} lines={1} width={width} center>{sign}</GiantTitle> : null}
    </View>
  );
}

const st = StyleSheet.create({
  cells: { flexDirection: "row", gap: 10, width: "100%", maxWidth: 460 },
  cell: { flex: 1, aspectRatio: 0.82, alignItems: "stretch", justifyContent: "center" },
  box: { borderRadius: 20 },
  ringed: { borderWidth: 3 },
  // Transparent, jamais caché : une vue invisible ne reçoit pas le doigt.
  field: { ...StyleSheet.absoluteFillObject, color: "transparent", backgroundColor: "transparent", fontSize: 40 },
});
