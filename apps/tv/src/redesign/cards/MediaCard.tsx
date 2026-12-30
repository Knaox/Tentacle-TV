import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { useInPreviewZone } from "../rows/BelowZonePage";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { AbsentArtwork } from "./AbsentArtwork";
import { CardBadge } from "./CardBadge";
import { CardFocusFooter } from "./CardFocusFooter";
import { CardFocusMarks } from "./CardFocusMarks";
import { CardFrame } from "./CardFrame";
import { CardMarkerLayer } from "./CardMarkerLayer";
import { CardShell } from "./CardShell";
import type { CardModel } from "./cardTypes";
import { useCardMetrics } from "./cardSizeMode";
import { useCardFocused, type CardFocused } from "./useCardFocused";
import { useCardPreviewFocus, type CardFocusWatch } from "./useCardPreviewFocus";
import type { RowPlace } from "../motion/useRowRecede";

/**
 * La carte d'un titre qui ne s'ouvre PAS (celle d'une rangée qui s'ouvre :
 * `openRow/OpenCard`) — deux formats, un seul modèle :
 * - `landscape` (16:9, 414 × 233) : une reprise, un épisode, « Déjà vu » ; son
 *   titre et sa ligne dessous ;
 * - `poster` (2:3) : l'affiche d'une grille ou d'une rangée de recherche.
 *
 * Au repos : l'image, la coche « vu », la progression. Au focus : le cadre
 * blanc, puis la note, Ma liste, le favori et la qualité dans l'image
 * (`CardFocusMarks`). Rien au centre de l'image, et aucune action SUR la
 * carte : OK fait l'action principale (la fiche d'une affiche, la lecture d'une
 * vignette), l'appui maintenu ouvre les actions.
 *
 * Sous la légende, au focus (`CardFocusFooter`) : la phrase de focus d'une
 * carte qui en a une (`card.focusNote`, la raison d'une recommandation), puis
 * — toute carte qui s'ouvre par l'appui maintenu (`onLongPress`) —
 * « Maintenir OK : plus d'options » : rien d'autre ne l'apprendrait.
 *
 * Un titre ABSENT de la bibliothèque (`card.absent`) garde la même carte : son
 * affiche grisée et son badge (`AbsentArtwork`) remplacent image et marques.
 *
 * L'ossature est celle de toute carte (`CardShell`) : la légende dessous,
 * puis la cible qui couvre image ET légende et ne porte que l'image — rien
 * ne la recouvre, et seule l'image suit le pouce (la parallaxe d'Apple TV).
 *
 * `previewable` (une carte de RANGÉE, ou d'une ligne de grille) : son focus
 * demande l'aperçu de sa bande-annonce (`useCardPreviewFocus`), qui se joue
 * dans la zone fixe en haut de l'écran. Fixé pour la vie de la carte : l'arbre
 * ne change pas. `previewWatch` (une grille) : un focus que la page a dépassé
 * ne demande pas d'aperçu.
 */

export interface MediaCardProps {
  card: CardModel;
  variant: "landscape" | "poster";
  /** Largeur ; la hauteur suit le format. Absente : celle de la taille des
   *  cartes réglée (`useCardMetrics`). */
  width?: number;
  /** Sa place dans une rangée : sans effet, les voisines ne reculent plus. */
  place?: RowPlace;
  focusKey?: string;
  /** Cacher la légende (les grilles, les rangées qui portent la leur). */
  hideCaption?: boolean;
  onPress?: () => void;
  onLongPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
  /** Son focus demande l'aperçu de sa bande-annonce (une rangée, une ligne de grille). */
  previewable?: boolean;
  /** Suit la page depuis le focus (une grille) : un focus dépassé ne demande pas d'aperçu. */
  previewWatch?: CardFocusWatch;
}

/** La légende, à 20 de l'image : le titre (27, ligne de 36) et une ligne de légende (24, ligne de 32). */
const CAPTION = { top: 20, title: 36, subtitle: 32 } as const;
export const MEDIA_CARD_CAPTION_HEIGHT = CAPTION.top + CAPTION.title + CAPTION.subtitle;
/** Une ligne de légende de plus (`card.subtitleLines`). */
export const MEDIA_CARD_SUBTITLE_LINE = CAPTION.subtitle;

/** Une affiche plus étroite prend les petites marques. */
const COMPACT_BELOW = 240;

export const MediaCard = memo(function MediaCard(props: MediaCardProps) {
  const cardFocus = useCardFocused(props.focusKey, props.onFocusChange);
  return props.previewable ? <PreviewableCard {...props} cardFocus={cardFocus} /> : <CardBody {...props} cardFocus={cardFocus} />;
});

/** Une carte de rangée (ou de ligne de grille) : son focus demande l'aperçu, joué dans la zone fixe. */
function PreviewableCard(props: MediaCardProps & { cardFocus: CardFocused }) {
  useCardPreviewFocus(props.card, props.cardFocus.focused, props.previewWatch);
  return <CardBody {...props} />;
}

function CardBody({ card, variant, width: forcedWidth, focusKey, hideCaption = false, onPress, onLongPress, cardFocus }: MediaCardProps & { cardFocus: CardFocused }) {
  const landscape = variant === "landscape";
  const frame = useCardMetrics()[variant];
  const width = forcedWidth ?? frame.width;
  const height = Math.round(landscape ? (width * 9) / 16 : width * 1.5);
  const compact = width < COMPACT_BELOW;
  const uri = landscape ? card.landscapeUri ?? card.posterUri : card.posterUri ?? card.landscapeUri;
  const { focused, onTargetFocusChange } = cardFocus;
  return (
    <CardShell
      focusKey={focusKey}
      width={width}
      frameHeight={height}
      front={focused}
      onPress={onPress}
      onLongPress={onLongPress}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={card.title}
      frame={
        <CardFrame width={width} height={height} radius={frame.radius} focused={focused} focusLayer={card.absent ? undefined : <CardFocusMarks card={card} focused={focused} width={width} compact={compact} />}>
          {/* L'image est clée par son adresse : une carte RECYCLÉE (grille)
              qui change de titre ne garde pas l'affiche précédente le temps
              que la sienne arrive — une Image d'iOS la garderait. */}
          {card.absent ? (
            <AbsentArtwork key={uri} absent={card.absent} uri={uri} title={card.title} year={card.subtitle} width={width} height={height} focused={focused} />
          ) : (
            <>
              {uri ? <Image key={uri} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : <MissingArt title={card.title} />}
              {card.badge ? <CardBadge label={card.badge} /> : null}
              <CardMarkerLayer markers={card.markers} progress={card.progress} compact={compact} />
            </>
          )}
        </CardFrame>
      }
    >
      {hideCaption ? null : <Caption card={card} focused={focused} hold={onLongPress !== undefined} width={width} />}
    </CardShell>
  );
}

/** Une œuvre sans image : son titre, écrit sur la couleur de la page. */
export function MissingArt({ title }: { title: string }) {
  const { ink2 } = useSkin();
  return (
    <View style={styles.missing}>
      <Text style={[styles.missingTitle, { color: ink2 }]} numberOfLines={4}>{title}</Text>
    </View>
  );
}

function Caption({ card, focused, hold, width }: { card: CardModel; focused: boolean; hold: boolean; width: number }) {
  const { ink, ink3 } = useSkin();
  // Dans une page à zone, la raison d'une recommandation se lit dans la zone (`ZoneText`), pas sous la carte.
  const inZone = useInPreviewZone();
  return (
    <View style={styles.caption}>
      <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{card.title}</Text>
      {card.subtitle ? <Text style={[styles.subtitle, { color: ink3 }]} numberOfLines={card.subtitleLines ?? 1}>{card.subtitle}</Text> : null}
      <CardFocusFooter note={focused && !inZone ? card.focusNote : undefined} hold={focused && hold} width={Math.max(width, Math.min(414, Math.round(width * 1.6)))} />
    </View>
  );
}

const styles = StyleSheet.create({
  missing: { flex: 1, padding: 22, justifyContent: "flex-end" },
  missingTitle: { ...fonts.displayText, fontSize: 32, lineHeight: 38 },
  caption: { marginTop: CAPTION.top },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: CAPTION.title },
  subtitle: { ...fonts.text[500], fontSize: 24, lineHeight: CAPTION.subtitle },
});
