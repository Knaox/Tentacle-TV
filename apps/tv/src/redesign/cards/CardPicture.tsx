import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";
import { NATIVE_RING } from "../focus/nativeRing";

/**
 * L'IMAGE d'une carte, qui porte son arrondi ELLE-MÊME. Le cadre de la carte ne
 * la rogne pas : une vue arrondie qui rogne ce qu'elle contient coûte au rendu
 * une passe hors écran, et une page montre quinze cartes (le budget du 30/12 :
 * vingt passes à la fois, tout compris). Sur Apple TV, `TentacleRoundImage.m`
 * porte cet arrondi jusqu'à la vue qui a les pixels.
 *
 * Clée par son adresse sur Apple TV : une carte RECYCLÉE (grille) qui
 * change de titre ne garde pas l'affiche précédente le temps que la sienne
 * arrive — une Image d'iOS la garderait. Celle d'Android s'efface d'elle-même en
 * changeant d'adresse : sa vue sert à l'affiche suivante, aucune n'est créée ni
 * détruite pendant qu'une rangée défile.
 *
 * Sans `uri` (une affiche fantôme, Android TV) : la vue est là, vide, prête à recevoir la sienne.
 *
 * `opacity` : une image qui peut s'éteindre, sans composer un groupe à part.
 * Donnée, elle l'est pour la vie de la carte, à 1 aussi : l'arbre ne change pas,
 * l'image ne se recharge pas quand elle s'éteint ou se rallume.
 */
export const CardPicture = memo(function CardPicture({ uri, radius = 0, opacity }: { uri?: string; radius?: number; opacity?: number }) {
  const image = (
    <Image
      key={NATIVE_RING ? undefined : uri}
      source={uri === undefined ? NO_SOURCE : { uri }}
      style={[styles.fill, { borderRadius: radius }]}
      resizeMode="cover"
      fadeDuration={0}
    />
  );
  if (opacity === undefined) return image;
  return <View needsOffscreenAlphaCompositing={false} style={[styles.fill, { opacity }]}>{image}</View>;
});

/** Rien à montrer encore : la vue de l'image attend la sienne. */
const NO_SOURCE: never[] = [];

const styles = StyleSheet.create({ fill: { ...StyleSheet.absoluteFillObject, borderCurve: "circular" } });
