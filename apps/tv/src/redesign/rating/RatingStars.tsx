import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { rulerStar } from "@tentacle-tv/tv-core";
import { Icon } from "../icons/Icon";
import { alpha } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";

/**
 * Une note en cinq étoiles pleines, demi-étoiles comprises (artefact « Mue TV »,
 * `.stars`) : notées, à la couleur vive ; la demi-étoile, la même à moitié
 * effacée ; éteintes, à peine plus claires que le fond. Affichage seul, jamais
 * focalisable. La demi-teinte est dans la COULEUR : aucune opacité à composer.
 */

/** 46 points de corps, un pictogramme à 1,2 : la taille de l'artefact. */
const SIZE = 55.2;
const GAP = 10;
const STARS = [1, 2, 3, 4, 5] as const;

export const RatingStars = memo(function RatingStars({ score, empty }: {
  /** Sur 10 ; `null` : cinq étoiles éteintes. */
  score: number | null;
  /** La teinte des étoiles éteintes, sur un fond où celle de la page se perdrait (le blanc du focus). */
  empty?: string;
}) {
  const { key, fill2 } = useSkin();
  const color = { full: key, half: alpha(key, 0.5), empty: empty ?? fill2 };
  return (
    <View style={styles.row}>
      {STARS.map((star) => (
        <Icon key={star} name="star" size={SIZE} color={color[rulerStar(score, star)]} />
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  row: { flexDirection: "row", gap: GAP },
});
