/**
 * Le fond du pied d'Octave sur tablette. Le verre de la barre, et en clair une couche de la page de plus : il porte une
 * frise, des temps et un cœur en couleur, qui demandent plus qu'un mot à l'encre.
 */
import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { useSkin } from "@/kit";
import { MorphGlass } from "@/kit/shell/MorphGlass";

export const MusicGlass = memo(function MusicGlass({ radius }: { radius: number }) {
  const { styles, mode } = useSkin();
  return (
    <>
      <MorphGlass radius={radius} />
      {mode === "light" ? <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { borderRadius: radius }, styles.fill.glassBar]} /> : null}
    </>
  );
});
