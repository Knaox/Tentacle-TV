import { formatCommunityRating, formatUserScore, type CardMarkers } from "@tentacle-tv/shared";
import { interTextWidth } from "../theme/interMetrics";

/**
 * Où se posent les marques d'une carte, DANS son image : au repos, la coche
 * « vu » en haut à droite et la barre de progression au pied
 * (`CardMarkerLayer`) ; au focus, la note en bas à gauche, l'épingle Ma liste
 * et favori en haut (`CardFocusMarks`), les badges de qualité en bas à droite
 * (`qualitySlot`).
 */

/** Le fond des marques posées sur une image : plein, il se lit sur toutes. */
export const MARK_BG = "#17131e";

/** Le rond de la coche « vu », son glyphe ; la version des petites affiches. */
export const SEEN_MARK = { size: 42, glyph: 24, sizeCompact: 34, glyphCompact: 20 } as const;

/** La barre de progression : son épaisseur, et son retrait des trois bords. */
export const PROGRESS_BAR = { height: 6, inset: 16, insetCompact: 12 } as const;

export const RATING_PILL = {
  height: 40,
  heightCompact: 34,
  /** Son pied, depuis le bas de l'image… */
  bottom: 12,
  /** …au-dessus de la barre de progression quand la carte en porte une. */
  bottomAboveBar: 34,
  padding: 12,
  paddingCompact: 10,
  /** L'écart entre l'étoile, la note et la note perso. */
  gap: 8,
  gapCompact: 6,
  /** Le glyphe des marqueurs (épingles) ; l'étoile de la note en fait 2 de moins. */
  glyph: 22,
  glyphCompact: 18,
  /** La note (Inter Bold) et la note perso (Inter ExtraBold). */
  fontSize: 22,
  /** La capsule de la note perso : ses marges, son écart, son étoile (6 de moins que le glyphe). */
  user: { padding: 8, gap: 4, height: 28, starInset: 6 },
} as const;

/** Le retrait des pastilles depuis les bords de l'image. */
export const MARKER_INSET = 12;

/** L'écart entre la note et les badges de qualité, sur la même rangée. */
const SLOT_GAP = 8;

/** Une note, globale ou perso, à montrer. */
export function showsRating(markers: CardMarkers): boolean {
  return markers.communityRating !== null || markers.userScore !== null;
}

/** Le pied des pastilles du bas : au-dessus de la barre de progression quand il y en a une. */
export function pillBottomOf(progress: number | undefined): number {
  return progress !== undefined ? RATING_PILL.bottomAboveBar : RATING_PILL.bottom;
}

/** La largeur de la pastille de note telle que `CardFocusMarks` la dessine. */
export function ratingPillWidth(markers: CardMarkers, compact: boolean): number {
  const R = RATING_PILL;
  const glyph = compact ? R.glyphCompact : R.glyph;
  const gap = compact ? R.gapCompact : R.gap;
  const parts: number[] = [];
  if (markers.communityRating !== null) {
    parts.push(glyph - 2, interTextWidth(formatCommunityRating(markers.communityRating), R.fontSize, "bold"));
  }
  if (markers.userScore !== null) {
    const score = interTextWidth(formatUserScore(markers.userScore), R.fontSize, "extrabold");
    parts.push(2 * R.user.padding + glyph - R.user.starInset + R.user.gap + score);
  }
  const content = parts.reduce((sum, part) => sum + part, 0) + gap * Math.max(0, parts.length - 1);
  return 2 * (compact ? R.paddingCompact : R.padding) + content;
}

/** La place des badges de qualité : leur pied, et leur largeur au plus. */
export interface QualitySlot {
  bottom: number;
  maxWidth: number;
}

/**
 * Les badges de qualité du focus, DANS l'image : en bas à droite, sur la
 * rangée de la note (au-dessus de la barre de progression), sans la croiser.
 */
export function qualitySlot(width: number, markers: CardMarkers, progress: number | undefined, compact: boolean): QualitySlot {
  const left = MARKER_INSET + (showsRating(markers) ? ratingPillWidth(markers, compact) + SLOT_GAP : 0);
  return { bottom: pillBottomOf(progress), maxWidth: Math.max(0, width - MARKER_INSET - left) };
}
