import { memo, useCallback, useEffect, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { ROW_STAGING, belowZoneFrameCap, rowHeadCards } from "@tentacle-tv/tv-core";
import { CARD_FOCUS_SCALE } from "../cards/cardFocus";
import { MEDIA_CARD_CAPTION_HEIGHT, MEDIA_CARD_SUBTITLE_LINE, MediaCard } from "../cards/MediaCard";
import type { CardModel } from "../cards/cardTypes";
import { mountProfile } from "../render/mountProfile";
import { useCardMetrics } from "../cards/cardSizeMode";
import { useInPreviewZone } from "./BelowZonePage";
import { CullingTrack } from "./CullingTrack";
import { PassingCell } from "./PassingCell";
import { ROW_HEADER_HEIGHT, RowHeader } from "./RowHeader";
import { useRowRewindPort } from "./rowRewindPort";
import { useStagedRow } from "./rowStage";

/**
 * Une rangée de cartes qui ne s'ouvrent pas : son en-tête (`RowHeader`), puis
 * ses vignettes ou ses affiches à l'horizontale, à 24 l'une de l'autre. Le
 * focus se dit par le cadre blanc de la carte ; ses voisines ne bougent pas :
 * un pas du focus ne redessine que les deux cartes qu'il quitte et atteint.
 * La clé de focus d'une carte est `${rowKey}:${index}`.
 *
 * Sur une page qui le demande (l'accueil, « Pour vous » : `rowRewindPort`),
 * la rangée se déclare avec sa remise au début — l'intégration la ramène à sa
 * première carte, sans animation, une fois sortie de l'écran.
 *
 * `stageRank` : sa place dans une page dont les rangées se montent par
 * échelons (`rowStage`, Android TV) — elle ne rend que les cartes libérées.
 * Chaque carte est mémoïsée avec des gestionnaires STABLES (`RowCard`) : une
 * rangée qui s'allonge, ou dont la liste change, ne redessine pas les cartes
 * qu'elle a déjà.
 *
 * Aucune de ses cartes ne demande l'aperçu de sa bande-annonce : le lecteur de
 * la page est posé DERRIÈRE elle, au rectangle d'une carte qui s'ouvre
 * (`openRow/OpenCardPage`), et rien ne s'ouvre ici — la vidéo jouait sous les
 * vignettes. Dans une page à zone, l'image de ses cartes ne dépasse pas ce que
 * la fenêtre sous la zone peut montrer, rangée focalisée entière (tv-core
 * `belowZoneFrameCap`) : une affiche en taille Grande y est un peu réduite, une
 * vignette jamais.
 */

/** Sous les cartes, avant la rangée suivante. */
const ROW_GAP = 58;
/** Ce que la rangée prend autour de l'image de ses cartes, une ligne de légende. */
export const MEDIA_ROW_CHROME = ROW_HEADER_HEIGHT + MEDIA_CARD_CAPTION_HEIGHT + ROW_GAP;

/** La plus haute image d'une rangée de page à zone, pour des légendes de `lines` lignes. */
function frameCapOf(lines: number): number {
  const chrome = ROW_HEADER_HEIGHT + MEDIA_CARD_CAPTION_HEIGHT + (lines - 1) * MEDIA_CARD_SUBTITLE_LINE;
  return belowZoneFrameCap(chrome, CARD_FOCUS_SCALE);
}

/** Le rapport hauteur / largeur de l'image d'une variante. */
const RATIO = { landscape: 9 / 16, poster: 3 / 2 } as const;

export interface MediaRowProps {
  rowKey: string;
  title: string;
  /** À côté du titre : combien de titres, ou un mot (« À demander »). */
  note?: string | number;
  cards: CardModel[];
  variant: "landscape" | "poster";
  cardWidth?: number;
  /** Retrait gauche du titre et de la première carte (la colonne de contenu). */
  inset: number;
  /** Elle défile sous la barre repliée : ce qui y passe s'efface (`PassingCell`). */
  underRail?: boolean;
  accessory?: React.ReactNode;
  /** Sa place dans une page échelonnée (`rowStage`), de haut en bas. */
  stageRank?: number;
  /** Les cartes clées par leur PLACE plutôt que par leur titre : une liste
   *  qui change entière (les résultats d'une frappe) REDESSINE ses cartes
   *  au lieu de les démonter et d'en monter d'autres. */
  recycleCards?: boolean;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}

export const MediaRow = memo(function MediaRow({
  rowKey,
  title,
  note,
  cards,
  variant,
  cardWidth,
  inset,
  underRail = false,
  accessory,
  stageRank,
  recycleCards = false,
  onPressCard,
  onLongPressCard,
  onFocusCard,
}: MediaRowProps) {
  const track = useRef<Animated.ScrollView>(null);
  // Où en est la rangée : ses cartes s'effacent en passant sous la barre.
  const scrollX = useSharedValue(0);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });
  // La largeur des cartes de la variante : celle de `MediaCard`, à la taille réglée — plafonnée
  // dans une page à zone, pour que la rangée focalisée y tienne entière (`frameCapOf`).
  const metrics = useCardMetrics();
  const inZone = useInPreviewZone();
  const lines = cards.some((card) => card.subtitleLines === 2) ? 2 : 1;
  const natural = cardWidth ?? metrics[variant].width;
  const width = inZone ? Math.min(natural, Math.floor(frameCapOf(lines) / RATIO[variant])) : natural;
  const rewind = useRowRewindPort();
  // Mode Lite : la tête ajustée à ce que la piste montre (`rowHeadCards`).
  const head = mountProfile().fitRowHeads ? rowHeadCards(1920 - inset, width + TV_STAGE.row.gap) : ROW_STAGING.headCards;
  const { shown, demand, retire } = useStagedRow(stageRank, cards.length, head);
  // La carte qui a le focus dans la rangée, ou null : jamais retirée sous le focus.
  const focusedIndex = useRef<number | null>(null);
  // La remise au début, relue à l'appel : la rangée ne s'inscrit qu'UNE fois au
  // port — s'y réinscrire (à chaque rendu, avant le 17/10) lui faisait oublier
  // qu'elle était défilée, et elle ne revenait plus au début.
  const toStart = useRef<() => void>(() => undefined);
  toStart.current = () => {
    track.current?.scrollTo({ x: 0, y: 0, animated: false });
    // Sortie de l'écran (ou page quittée) : elle revient à sa tête (mode Lite),
    // à l'image suivante — sauf si le focus est (revenu) sur sa queue.
    if (!mountProfile().retireOffscreenRows) return;
    requestAnimationFrame(() => {
      if (focusedIndex.current === null || focusedIndex.current < head) retire();
    });
  };
  useEffect(() => rewind?.register(rowKey, () => toStart.current()), [rewind, rowKey]);
  const onItemFocus = useCallback(
    (index: number, focused: boolean, card: CardModel) => {
      if (focused) focusedIndex.current = index;
      else if (focusedIndex.current === index) focusedIndex.current = null;
      if (!focused) return;
      // Parcourue : ce que l'échelonnement ne lui a pas encore monté passe
      // devant. Queues à la demande (mode Lite) : seulement quand le focus
      // quitte la première carte — la rangée défile ; descendre de rangée en
      // rangée ne monte aucune queue.
      if (mountProfile().rowTails === "eager" || index > 0) demand();
      onFocusCard?.(card);
    },
    [onFocusCard, demand],
  );

  // Rien tant que l'échelonnement ne lui a rien libéré : jamais une piste
  // vide (une ScrollView sans cartes prendrait le focus sur Android).
  if (cards.length === 0 || shown === 0) return null;
  return (
    <View style={styles.row}>
      <RowHeader title={title} note={note} inset={inset} accessory={accessory} />
      <Animated.ScrollView
        ref={track}
        horizontal
        onScroll={underRail ? onScroll : undefined}
        scrollEventThrottle={16}
        showsHorizontalScrollIndicator={false}
        style={styles.track}
        contentContainerStyle={[styles.content, { paddingLeft: inset, paddingRight: TV_STAGE.safe.x }]}
      >
        <CullingTrack gap={TV_STAGE.row.gap}>
          {cards.slice(0, shown).map((card, index) => {
            const key = recycleCards ? index : card.id;
            const cell = (
              <RowCard
                key={key}
                card={card}
                index={index}
                rowKey={rowKey}
                variant={variant}
                width={width}
                onPressCard={onPressCard}
                onLongPressCard={onLongPressCard}
                onItemFocus={onItemFocus}
              />
            );
            if (!underRail) return cell;
            return <PassingCell key={key} scrollX={scrollX} left={inset + index * (width + TV_STAGE.row.gap)}>{cell}</PassingCell>;
          })}
        </CullingTrack>
      </Animated.ScrollView>
    </View>
  );
});

/** Une carte de la rangée, ses gestionnaires liés à SA carte une fois pour toutes. */
const RowCard = memo(function RowCard({
  card,
  index,
  rowKey,
  variant,
  width,
  onPressCard,
  onLongPressCard,
  onItemFocus,
}: {
  card: CardModel;
  index: number;
  rowKey: string;
  variant: MediaRowProps["variant"];
  width?: number;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onItemFocus: (index: number, focused: boolean, card: CardModel) => void;
}) {
  const onPress = useMemo(() => (onPressCard ? () => onPressCard(card) : undefined), [onPressCard, card]);
  const onLongPress = useMemo(() => (onLongPressCard ? () => onLongPressCard(card) : undefined), [onLongPressCard, card]);
  const onFocusChange = useCallback((focused: boolean) => onItemFocus(index, focused, card), [onItemFocus, index, card]);
  return (
    <MediaCard card={card} focusKey={`${rowKey}:${index}`} onPress={onPress} onLongPress={onLongPress} onFocusChange={onFocusChange} variant={variant} width={width} />
  );
});

const styles = StyleSheet.create({
  row: { marginBottom: ROW_GAP },
  // Le débord laisse la place au cadre blanc des cartes.
  track: { overflow: "visible" },
  content: { gap: TV_STAGE.row.gap },
});
