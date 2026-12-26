import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Svg, { Path } from "react-native-svg";
import type { RapidQr } from "@tentacle-tv/core/generated/RapidQr";
import { qrPath } from "./qrPath";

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
