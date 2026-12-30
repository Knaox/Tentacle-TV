import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Icon } from "../icons/Icon";
import { useSkin } from "../skin/SkinProvider";

/**
 * La coche d'une ligne : à la couleur vive quand elle est posée, un contour
 * sinon. Elle ne change pas quand sa ligne devient blanche : on voit d'un
 * regard ce qui est coché, focus ou non.
 */
export interface CheckMarkProps {
  checked: boolean;
  /** Sans effet : la coche ne change plus au focus. Reste accepté pour les appels d'avant. */
  focused?: boolean;
  size?: number;
}

export const CheckMark = memo(function CheckMark({ checked, size = 42 }: CheckMarkProps) {
  const skin = useSkin();
  const box = { width: size, height: size, borderRadius: Math.round(size * 0.31), borderCurve: "circular" as const };
  if (!checked) return <View style={[box, styles.empty, { borderColor: skin.ink3 }]} />;
  return (
    <View style={[box, styles.center, { backgroundColor: skin.key }]}>
      <Icon name="check" size={Math.round(size * 0.62)} color={skin.onKey} />
    </View>
  );
});

const styles = StyleSheet.create({
  empty: { borderWidth: 3 },
  center: { alignItems: "center", justifyContent: "center" },
});
