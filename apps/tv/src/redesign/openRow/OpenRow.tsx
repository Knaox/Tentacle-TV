import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { ROW_STAGING, openRowHead, openRowMounted, rowHeadCards, trailerPreviewWarmWindow, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { cardIndexOf } from "../cards/cardFocusKeys";
import type { CardModel } from "../cards/cardTypes";
import { useCardPreviewWarm } from "../cards/trailerPreviewPort";
import { useForcedFocusKey } from "../focus/focusPreview";
import { mountProfile } from "../render/mountProfile";
import { CullingTrack } from "../rows/CullingTrack";
import { RowHeader } from "../rows/RowHeader";
import { useRowRewindPort } from "../rows/rowRewindPort";
import { useStagedRow } from "../rows/rowStage";
import { useSkin } from "../skin/SkinProvider";
import { OpenCard, type OpenRowPlace } from "./OpenCard";
import { PassedSection, useSectionFocus } from "./pageSections";

/**
 * Une rangée à cartes qui S'OUVRENT (tv-core `cards/openCard.ts`) — l'Accueil,
 * « Pour vous », les listes et les bibliothèques : son titre (et ce qu'on en
 * dit : le nombre de titres d'une rangée de bibliothèque, « À demander »), ses
 * affiches, et la carte focalisée ouverte en 16:9 au bord gauche (la section :
 * `rowRevealStart`), ses détails DANS la carte. La hauteur de la rangée est FIXE
 * (`metrics.rowHeight`) : un pas du focus ne remet rien en page. Le focus passé
 * plus bas, elle s'efface (`PassedSection`).
 *
 * La piste garde de quoi poser sa DERNIÈRE carte au bord gauche (la marge de
 * fin : l'écran moins une affiche). La rangée revient à son début une fois
 * sortie de l'écran (`rowRewindPort`, comme `MediaRow`), et se monte par
 * échelons (`rowStage`, Android TV). La clé de focus d'une carte est
 * `${rowKey}:${index}`.
 */

export interface OpenRowProps {
  rowKey: string;
  title: string;
  /** À côté du titre : le nombre de titres d'une rangée de bibliothèque, un mot (« À demander »), une phrase (« Collection de 8 films, 2 vus »). */
  count?: number | string;
  cards: CardModel[];
  metrics: OpenCardMetrics;
  inset: number;
  accessory?: React.ReactNode;
  stageRank?: number;
  /** Son rang parmi les sections de la page (`pageSections`). */
  rank?: number;
  /** Ses titres ne sont pas encore là : des affiches fantômes, à la même hauteur (rien ne bouge à leur arrivée). */
  pending?: boolean;
  /** Le focus approche de la dernière carte chargée : la suite. */
  onNearEnd?: () => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}

const VIEWPORT = 1920;
/** À tant de cartes de la fin chargée, la suite est demandée. */
const NEAR_END = 8;
/** Les affiches fantômes d'une rangée en attente. */
const PENDING_CARDS = 6;

export const OpenRow = memo(function OpenRow({
  rowKey, title, count, cards, metrics, inset, accessory, stageRank, rank, pending = false, onNearEnd, onPressCard, onLongPressCard, onFocusCard,
}: OpenRowProps) {
  const forced = useForcedFocusKey();
  const track = useRef<ScrollView>(null);
  const head = mountProfile().fitRowHeads ? rowHeadCards(VIEWPORT - inset, metrics.step) : ROW_STAGING.headCards;
  const { shown, demand } = useStagedRow(stageRank, cards.length, head);
  const onSectionFocus = useSectionFocus(rank);
  // La carte ouverte, -1 : aucune ; et la dernière focalisée, que la rangée pose au bord gauche.
  const opened = useSharedValue(-1);
  const anchor = useSharedValue(forced !== null ? cardIndexOf(forced, rowKey) ?? 0 : 0);
  // Les cartes montées : la tête, puis quelques-unes d'avance à mesure que le focus avance (tv-core `openRowMounted`).
  const openHead = openRowHead(metrics, inset);
  const [mounted, setMounted] = useState(() => openRowMounted(0, openHead, forced !== null ? cardIndexOf(forced, rowKey) ?? -1 : -1, cards.length));
  const mountedRef = useRef(mounted);
  mountedRef.current = mounted;
  const rewind = useRowRewindPort();
  const toStart = useRef<() => void>(() => undefined);
  toStart.current = () => {
    track.current?.scrollTo({ x: 0, y: 0, animated: false });
    anchor.value = 0;
    placed.current = 0;
  };
  useEffect(() => rewind?.register(rowKey, () => toStart.current()), [rewind, rowKey]);
  // La dernière carte est partie alors que la rangée était calée sur elle : la voilà calée sur la nouvelle dernière.
  const placed = useRef(0);
  useEffect(() => {
    if (placed.current < cards.length || cards.length === 0) return;
    placed.current = cards.length - 1;
    anchor.value = placed.current;
  }, [cards.length, anchor]);
  const { step } = metrics;
  const moved = useCallback((index: number) => {
    anchor.value = index;
    placed.current = index;
    track.current?.scrollTo({ x: index * step, y: 0, animated: false });
  }, [anchor, step]);
  const warm = useCardPreviewWarm();
  const latest = useRef(cards);
  latest.current = cards;
  const nearEnd = useRef(onNearEnd);
  nearEnd.current = onNearEnd;

  const onItemFocus = useCallback(
    (index: number, isFocused: boolean, card: CardModel) => {
      if (!isFocused) return;
      onSectionFocus(`${rowKey}:${index}`);
      anchor.value = index;
      placed.current = index;
      const next = openRowMounted(mountedRef.current, openHead, index, latest.current.length);
      if (next !== mountedRef.current) setMounted(next);
      if (mountProfile().rowTails === "eager" || index > 0) demand();
      if (index >= latest.current.length - NEAR_END) nearEnd.current?.();
      if (warm) {
        const [start, end] = trailerPreviewWarmWindow(index, latest.current.length);
        warm(latest.current.slice(start, end));
      }
      onFocusCard?.(card);
    },
    [onSectionFocus, rowKey, anchor, openHead, demand, warm, onFocusCard],
  );
  if (pending) return <PendingRow title={title} metrics={metrics} inset={inset} />;
  if (cards.length === 0 || shown === 0) return null;
  return (
    <PassedSection rank={rank}>
      <View style={{ height: metrics.rowHeight }}>
        <RowHeader title={title} note={count} inset={inset} accessory={accessory} />
        <ScrollView
          ref={track}
          horizontal
          showsHorizontalScrollIndicator={false}
          style={styles.track}
          contentContainerStyle={{ paddingLeft: inset, paddingRight: VIEWPORT - inset - metrics.posterWidth, gap: metrics.gap }}
        >
          <CullingTrack gap={metrics.gap}>
            {cards.slice(0, Math.min(shown, Math.max(mounted, Math.min(openHead, cards.length)))).map((card, index) => (
              <RowCard key={card.id} card={card} index={index} opened={opened} anchor={anchor} moved={moved} rowKey={rowKey} metrics={metrics} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onItemFocus={onItemFocus} />
            ))}
          </CullingTrack>
        </ScrollView>
      </View>
    </PassedSection>
  );
});

/** Une rangée en attente : son titre et des affiches fantômes, immobiles (rien ne s'anime au repos). */
function PendingRow({ title, metrics, inset }: { title: string; metrics: OpenCardMetrics; inset: number }) {
  const { fill } = useSkin();
  return (
    <View style={{ height: metrics.rowHeight }}>
      <RowHeader title={title} inset={inset} />
      <View style={[styles.pending, { paddingLeft: inset, gap: metrics.gap }]}>
        {Array.from({ length: PENDING_CARDS }, (_, i) => (
          <View key={i} style={{ width: metrics.posterWidth, height: metrics.height, borderRadius: metrics.posterRadius, backgroundColor: fill }} />
        ))}
      </View>
    </View>
  );
}

/** Une carte de la rangée, ses gestionnaires liés à SA carte une fois pour toutes. */
const RowCard = memo(function RowCard({ card, index, opened, anchor, moved, rowKey, metrics, onPressCard, onLongPressCard, onItemFocus }: {
  card: CardModel;
  index: number;
  opened: OpenRowPlace["opened"];
  anchor: OpenRowPlace["anchor"];
  moved: OpenRowPlace["moved"];
  rowKey: string;
  metrics: OpenCardMetrics;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onItemFocus: (index: number, focused: boolean, card: CardModel) => void;
}) {
  const place = useMemo(() => ({ opened, anchor, index, moved }), [opened, anchor, index, moved]);
  const onPress = useMemo(() => (onPressCard ? () => onPressCard(card) : undefined), [onPressCard, card]);
  const onLongPress = useMemo(() => (onLongPressCard ? () => onLongPressCard(card) : undefined), [onLongPressCard, card]);
  const onFocusChange = useCallback((isFocused: boolean) => onItemFocus(index, isFocused, card), [onItemFocus, index, card]);
  return <OpenCard card={card} place={place} metrics={metrics} focusKey={`${rowKey}:${index}`} onPress={onPress} onLongPress={onLongPress} onFocusChange={onFocusChange} />;
});

const styles = StyleSheet.create({
  // Le débord laisse la place à la carte ouverte et à son cadre.
  track: { overflow: "visible", flexGrow: 0 },
  pending: { flexDirection: "row", overflow: "hidden" },
});
