import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";

/** Le décor du titre, assombri : ce qui tient l'écran quand le film n'y est pas. Sans image, du noir. */
export const Backdrop = memo(function Backdrop({ image, light = 0.45, solid = true }: { image: string | null; light?: number; solid?: boolean }) {
  return (
    <View pointerEvents="none" style={[StyleSheet.absoluteFill, solid && st.black]}>
      {image ? <Image source={image} style={[StyleSheet.absoluteFill, { opacity: light }]} contentFit="cover" transition={260} accessible={false} /> : null}
    </View>
  );
});

const st = StyleSheet.create({ black: { backgroundColor: "#000" } });
