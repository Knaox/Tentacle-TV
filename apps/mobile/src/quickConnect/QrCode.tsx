import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Svg, { Path } from "react-native-svg";
import type { RapidQr } from "@tentacle-tv/core/generated/RapidQr";

/** Les modules noirs d'une ligne, en traits : un rectangle par suite, jamais un par module. */
export function qrPath({ rows, quietZone }: RapidQr): string {
  let path = "";
  rows.forEach((row, y) => {
    for (const run of row.matchAll(/1+/g)) path += `M${run.index + quietZone} ${y + quietZone}h${run[0].length}v1h-${run[0].length}z`;
  });
  return path;
}

/** Un QR code du moteur, NOIR SUR BLANC quel que soit le thème, sa marge comprise : un lecteur ne lit pas l'inverse. */
export const QrCode = memo(function QrCode({ qr, size, label }: { qr: RapidQr; size: number; label: string }) {
  const side = qr.size + 2 * qr.quietZone;
  const path = useMemo(() => qrPath(qr), [qr]);
  return (
    <View style={[st.sheet, { width: size, height: size }]} accessible accessibilityRole="image" accessibilityLabel={label}>
      <Svg width={size} height={size} viewBox={`0 0 ${side} ${side}`}><Path d={path} fill="#000000" /></Svg>
    </View>
  );
});

const st = StyleSheet.create({ sheet: { backgroundColor: "#ffffff", borderRadius: 26, overflow: "hidden" } });
