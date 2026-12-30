import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { ProgressBar } from "../controls/ProgressBar";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { AbsentArtwork } from "./AbsentArtwork";
import { CardFrame } from "./CardFrame";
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
 * Rien d'autre que l'image, au repos comme au focus (artefact « Mue TV », `.pc`
 * et `.wide`) : une vignette porte ce qui en est lu, une affiche rien. Le focus,
 * c'est le cadre blanc. Aucune action SUR la carte : OK fait l'action
 * principale, l'appui maintenu ouvre les autres.
 *
 * Un titre ABSENT de la bibliothèque (`card.absent`) garde la même carte : son
 * affiche grisée et son badge (`AbsentArtwork`) remplacent l'image.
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

/** La légende, à 20 de l'image : le titre (27, ligne de 38) et une ligne de légende (24, ligne de 34). */
const CAPTION = { top: 20, title: 38, subtitle: 34 } as const;
export const MEDIA_CARD_CAPTION_HEIGHT = CAPTION.top + CAPTION.title + CAPTION.subtitle;
/** Une ligne de légende de plus (`card.subtitleLines`). */
export const MEDIA_CARD_SUBTITLE_LINE = CAPTION.subtitle;

/** Le retrait de la barre de ce qui est lu, dans une vignette (`.im .bar`). */
const BAR_INSET = 14;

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
      flightUri={card.absent || card.opensWall ? null : uri}
      flightPalette={card.palette}
      frame={
        <CardFrame width={width} height={height} radius={frame.radius} focused={focused}>
          {/* L'image est clée par son adresse : une carte RECYCLÉE (grille)
              qui change de titre ne garde pas l'affiche précédente le temps
              que la sienne arrive — une Image d'iOS la garderait. */}
          {card.absent ? (
            <AbsentArtwork key={uri} absent={card.absent} uri={uri} title={card.title} year={card.subtitle} width={width} height={height} focused={focused} />
          ) : (
            <>
              {uri ? <Image key={uri} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : <MissingArt title={card.title} />}
              {landscape && card.progress !== undefined ? <ProgressBar value={card.progress} style={styles.bar} /> : null}
            </>
          )}
        </CardFrame>
      }
    >
      {hideCaption ? null : <Caption card={card} />}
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

function Caption({ card }: { card: CardModel }) {
  const { ink, ink3 } = useSkin();
  return (
    <View style={styles.caption}>
      <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{card.title}</Text>
      {card.subtitle ? <Text style={[styles.subtitle, { color: ink3 }]} numberOfLines={card.subtitleLines ?? 1}>{card.subtitle}</Text> : null}
    </View>
  );
}

const styles = StyleSheet.create({
  missing: { flex: 1, padding: 22, justifyContent: "flex-end" },
  missingTitle: { ...fonts.displayText, fontSize: 32, lineHeight: 38 },
  bar: { position: "absolute", left: BAR_INSET, right: BAR_INSET, bottom: BAR_INSET },
  caption: { marginTop: CAPTION.top },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: CAPTION.title },
  subtitle: { ...fonts.text[500], fontSize: 24, lineHeight: CAPTION.subtitle },
});
