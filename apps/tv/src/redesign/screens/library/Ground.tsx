import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { useSkin } from "../../skin/SkinProvider";

/** Le fond d'une page : l'aplat de sa peau, dès la première image, puis sa couleur en fondu quand elle change. */
export const Ground = memo(function Ground({ palette }: { palette: ArtworkPalette }) {
  const { bg } = useSkin();
  return (
    <View style={[StyleSheet.absoluteFill, { backgroundColor: bg }]} pointerEvents="none">
      <AmbientBackdrop palette={palette} />
    </View>
  );
});
