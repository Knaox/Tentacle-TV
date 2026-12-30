import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Icon } from "../icons/Icon";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";

/**
 * La coche d'une ligne : à la couleur vive quand elle est posée, un contour
 * sinon. `focused` : la ligne est blanche, la coche passe au sombre.
 */
export interface CheckMarkProps {
  checked: boolean;
  focused?: boolean;
  size?: number;
}

export const CheckMark = memo(function CheckMark({ checked, focused = false, size = 42 }: CheckMarkProps) {
  const skin = useSkin();
  const box = { width: size, height: size, borderRadius: Math.round(size * 0.31) };
  if (!checked) return <View style={[box, styles.empty, { borderColor: focused ? FOCUS_INK_SOFT : skin.ink3 }]} />;
  return (
    <View style={[box, styles.center, { backgroundColor: focused ? FOCUS_INK : skin.key }]}>
      <Icon name="check" size={Math.round(size * 0.62)} color={focused ? FOCUS_WHITE : skin.onKey} />
    </View>
  );
});

const styles = StyleSheet.create({
  empty: { borderWidth: 3 },
  center: { alignItems: "center", justifyContent: "center" },
});
