import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, Press, Txt, useSkin, type IconName } from "@/kit";
import { haptic } from "@/utils/haptics";

interface PinKeysProps {
  /** La hauteur d'une touche ; elle suit la place offerte. */
  size: number;
  gap: number;
  disabled: boolean;
  onDigit: (digit: string) => void;
  onErase: () => void;
  onBack: () => void;
  words: { back: string; erase: string; digit: (digit: string) => string };
}

const DIGITS = ["1", "2", "3", "4", "5", "6", "7", "8", "9"] as const;
const WIDTH = 76;

/** Le pavé : neuf chiffres, puis revenir, zéro, effacer. La main ne cherche pas : c'est celui du téléphone. */
export const PinKeys = memo(function PinKeys({ size, gap, disabled, onDigit, onErase, onBack, words }: PinKeysProps) {
  return (
    <View style={[st.pad, { rowGap: gap }]}>
      {DIGITS.map((digit) => <Digit key={digit} digit={digit} size={size} disabled={disabled} label={words.digit(digit)} onPress={onDigit} />)}
      <Side icon="arrow_left-bold" size={size} label={words.back} onPress={onBack} />
      <Digit digit="0" size={size} disabled={disabled} label={words.digit("0")} onPress={onDigit} />
      <Side icon="backspace-regular" size={size} label={words.erase} disabled={disabled} onPress={onErase} />
    </View>
  );
});

const Digit = memo(function Digit({ digit, size, label, disabled, onPress }: { digit: string; size: number; label: string; disabled: boolean; onPress: (digit: string) => void }) {
  const { styles } = useSkin();
  const press = useCallback(() => { haptic("select"); onPress(digit); }, [digit, onPress]);
  return (
    <Press testID={`pin-${digit}`} label={label} disabled={disabled} scale={0.93} onPress={press} style={[st.key, { height: size }]}>
      <Animated.View style={[StyleSheet.absoluteFill, { borderRadius: size / 2 }, styles.fill.fill2]} />
      <Txt kind="strong" num allowFontScaling={false} style={st.digit}>{digit}</Txt>
    </Press>
  );
});

function Side({ icon, size, label, disabled, onPress }: { icon: IconName; size: number; label: string; disabled?: boolean; onPress: () => void }) {
  return (
    <Press label={label} disabled={disabled} scale={0.9} onPress={onPress} style={[st.key, { height: size }]}>
      <Icon name={icon} size={26} />
    </Press>
  );
}

const st = StyleSheet.create({
  pad: { width: WIDTH * 3 + 48, flexDirection: "row", flexWrap: "wrap", columnGap: 24, alignSelf: "center" },
  key: { width: WIDTH, alignItems: "center", justifyContent: "center" },
  digit: { fontSize: 29, lineHeight: 36 },
});
