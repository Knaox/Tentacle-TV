import { memo } from "react";
import { StyleSheet, View } from "react-native";

/**
 * Les COINS d'une image, peints de la couleur de ce qui est derrière elle :
 * l'image reste carrée, l'œil la voit arrondie, et rien n'est rogné. Une image
 * arrondie de React Native, ou une vue arrondie qui rogne son image, demande au
 * rendu une surface hors écran chacune ; ceci, aucune (une vue sans enfant, un
 * anneau étiré depuis quelques points).
 *
 * À poser en DERNIER enfant d'une vue qui a la taille de l'image, sans
 * `overflow: "hidden"` : il en déborde de quelques points, dans la même couleur.
 * Seulement sur un APLAT dont on connaît la couleur ; sur du verre ou une photo,
 * ses coins se verraient.
 */

/** L'épaisseur de l'anneau : assez pour couvrir le coin carré, à (√2 − 1) × rayon. */
const widthOf = (radius: number) => Math.ceil(radius * 0.42) + 1;

export const CornerCover = memo(function CornerCover({ radius, color }: { radius: number; color: string }) {
  const width = widthOf(radius);
  return (
    <View
      pointerEvents="none"
      style={[styles.ring, { top: -width, left: -width, right: -width, bottom: -width, borderWidth: width, borderRadius: radius + width, borderColor: color }]}
    />
  );
});

const styles = StyleSheet.create({
  ring: { position: "absolute", borderCurve: "circular" },
});
