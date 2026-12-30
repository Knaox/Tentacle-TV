import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";

/**
 * L'IMAGE d'une carte, qui porte son arrondi ELLE-MÊME. Le cadre de la carte ne
 * la rogne pas : une vue arrondie qui rogne ce qu'elle contient coûte au rendu
 * une passe hors écran, et une page montre quinze cartes (le budget du 30/12 :
 * vingt passes à la fois, tout compris). Sur Apple TV, `TentacleRoundImage.m`
 * porte cet arrondi jusqu'à la vue qui a les pixels.
 *
 * Clée par son adresse chez l'appelant ou ici : une carte RECYCLÉE (grille) qui
 * change de titre ne garde pas l'affiche précédente le temps que la sienne
 * arrive — une Image d'iOS la garderait.
 *
 * `opacity` : une image éteinte, posée sans composer un groupe à part.
 */
export const CardPicture = memo(function CardPicture({ uri, radius = 0, opacity }: { uri: string; radius?: number; opacity?: number }) {
  const image = (
    <Image
      key={uri}
      source={{ uri }}
      style={[styles.fill, { borderRadius: radius }]}
      resizeMode="cover"
      fadeDuration={0}
    />
  );
  if (opacity === undefined || opacity >= 1) return image;
  return <View needsOffscreenAlphaCompositing={false} style={[styles.fill, { opacity }]}>{image}</View>;
});

const styles = StyleSheet.create({ fill: { ...StyleSheet.absoluteFillObject, borderCurve: "circular" } });
