import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Svg, { Path } from "react-native-svg";
import { STAR_PATH, STAR_VIEWBOX, formatCommunityRating, formatUserScore } from "@tentacle-tv/shared";
import { BrandGradient } from "../brand/BrandGradient";
import { colors, fonts } from "../theme/tokens";
import { CardQualityBadges } from "./CardQualityBadges";
import type { CardModel } from "./cardTypes";
import { MARK_BG, MARKER_INSET, pillBottomOf, RATING_PILL, SEEN_MARK, showsRating } from "./cardMarkerGeometry";
import { ToggleGlyph } from "./ToggleGlyph";

/**
 * Ce que dit l'image d'une carte FOCALISÉE qui ne s'ouvre pas (une grille, une
 * vignette, la recherche, une fiche) : la note en bas à gauche — la globale,
 * puis la sienne au dégradé —, Ma liste et le favori en haut à droite, à côté
 * de la coche « vu », la qualité en bas à droite. Monté avec le focus
 * (`CardFrame focusLayer`) : rien au repos. Dans le sous-arbre de la cible,
 * jamais par-dessus elle.
 */
export const CardFocusMarks = memo(function CardFocusMarks({ card, focused, width, compact }: {
  card: CardModel;
  focused: boolean;
  /** La largeur de l'image. */
  width: number;
  /** Une affiche (de petites pastilles) plutôt qu'une vignette. */
  compact: boolean;
}) {
  const { markers, progress } = card;
  const kept = markers.statuses.filter((kind) => kind !== "watched");
  const seen = kept.length !== markers.statuses.length;
  const glyph = compact ? RATING_PILL.glyphCompact : RATING_PILL.glyph;
  const mark = compact ? SEEN_MARK.sizeCompact : SEEN_MARK.size;
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      {kept.length > 0 ? (
        <View style={[styles.pill, styles.kept, { height: mark, borderRadius: mark / 2, right: MARKER_INSET + (seen ? mark + 8 : 0) }]}>
          {kept.map((kind) => (
            <ToggleGlyph key={kind} kind={kind} active color={colors.onMedia} size={glyph} />
          ))}
        </View>
      ) : null}
      {showsRating(markers) ? <RatingPill card={card} glyph={glyph} compact={compact} /> : null}
      {card.quality && !card.absent ? (
        <CardQualityBadges quality={card.quality} focused={focused} width={width} markers={markers} progress={progress} compact={compact} />
      ) : null}
    </View>
  );
});

function RatingPill({ card: { markers, progress }, glyph, compact }: { card: CardModel; glyph: number; compact: boolean }) {
  return (
    <View style={[styles.pill, styles.rating, compact && styles.pillCompact, { bottom: pillBottomOf(progress) }]}>
      {markers.communityRating !== null ? (
        <>
          <Star size={glyph - 2} />
          <Text style={styles.value}>{formatCommunityRating(markers.communityRating)}</Text>
        </>
      ) : null}
      {markers.userScore !== null ? (
        <View style={styles.userScore}>
          <BrandGradient style={styles.userScoreFill} />
          <Star size={glyph - RATING_PILL.user.starInset} />
          <Text style={styles.userValue}>{formatUserScore(markers.userScore)}</Text>
        </View>
      ) : null}
    </View>
  );
}

function Star({ size }: { size: number }) {
  return (
    <Svg width={size} height={size} viewBox={STAR_VIEWBOX}>
      <Path d={STAR_PATH} fill={colors.onMedia} />
    </Svg>
  );
}

const styles = StyleSheet.create({
  pill: {
    position: "absolute",
    flexDirection: "row",
    alignItems: "center",
    gap: RATING_PILL.gap,
    height: RATING_PILL.height,
    paddingHorizontal: RATING_PILL.padding,
    borderRadius: RATING_PILL.height / 2,
    backgroundColor: MARK_BG,
  },
  pillCompact: { height: RATING_PILL.heightCompact, paddingHorizontal: RATING_PILL.paddingCompact, borderRadius: RATING_PILL.heightCompact / 2, gap: RATING_PILL.gapCompact },
  kept: { top: MARKER_INSET },
  rating: { left: MARKER_INSET },
  value: { ...fonts.bold, fontSize: RATING_PILL.fontSize, color: colors.onMedia },
  userScore: {
    flexDirection: "row",
    alignItems: "center",
    gap: RATING_PILL.user.gap,
    paddingHorizontal: RATING_PILL.user.padding,
    height: RATING_PILL.user.height,
    borderRadius: RATING_PILL.user.height / 2,
    overflow: "hidden",
  },
  // Android ne rogne pas un dégradé enfant d'un parent arrondi sans fond : il prend l'arrondi lui-même.
  userScoreFill: { borderRadius: RATING_PILL.user.height / 2 },
  userValue: { ...fonts.extrabold, fontSize: RATING_PILL.fontSize, color: colors.onPlay },
});
