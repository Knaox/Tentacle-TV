/**
 * Le fond de ce qui flotte avec la musique : le mini-lecteur du téléphone, le pied d'Octave sur tablette. Le verre de la barre,
 * et en clair une couche de la page de plus : il passe sur des affiches sombres et des listes, en prenait le gris, et ses
 * mots ne se lisaient plus.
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
