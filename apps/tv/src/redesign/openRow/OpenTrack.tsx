import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { openRowHead, openRowMounted, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { cardIndexOf } from "../cards/cardFocusKeys";
import type { CardModel } from "../cards/cardTypes";
import { useForcedFocusKey } from "../focus/focusPreview";
import { OpenCard, type OpenRowPlace } from "./OpenCard";
import { TRACK_VIEWPORT, type OpenTrackProps } from "./openTrackTypes";

/**
 * La PISTE d'une rangée à cartes qui s'ouvrent : ce qui défile, et ce que le
 * focus y change. Apple TV — l'index ouvert et le dernier focalisé sont des
 * valeurs partagées que chaque carte lit sur le fil d'interface ; les cartes se
 * montent à mesure que le focus avance, et restent.
 * `OpenTrack.android.tsx` : la même rangée, dont les vues se recyclent et dont le
 * natif joue le mouvement.
 *
 * Elle garde de quoi poser sa DERNIÈRE carte au bord gauche (la marge de fin :
 * l'écran moins une affiche).
 */
/** Combien de cartes la piste peut monter : toutes, peu à peu. */
export const openTrackLimit = (total: number, _metrics: OpenCardMetrics, _inset: number): number => total;

export const OpenTrack = memo(function OpenTrack({ rowKey, cards, shown, metrics, inset, toStart, onItemFocus, onPressCard, onLongPressCard }: OpenTrackProps) {
  const forced = useForcedFocusKey();
  const track = useRef<ScrollView>(null);
  // La carte ouverte, -1 : aucune ; et la dernière focalisée, que la rangée pose au bord gauche.
  const opened = useSharedValue(-1);
  const anchor = useSharedValue(forced !== null ? cardIndexOf(forced, rowKey) ?? 0 : 0);
  // Les cartes montées : la tête, puis quelques-unes d'avance à mesure que le focus avance (tv-core `openRowMounted`).
  const head = openRowHead(metrics, inset);
  const [mounted, setMounted] = useState(() => openRowMounted(0, head, forced !== null ? cardIndexOf(forced, rowKey) ?? -1 : -1, cards.length));
  const live = useRef({ mounted, total: cards.length });
  live.current = { mounted, total: cards.length };
  // La carte sur laquelle la rangée est calée.
  const placed = useRef(0);
  useLayoutEffect(() => {
    toStart.current = () => {
      track.current?.scrollTo({ x: 0, y: 0, animated: false });
      anchor.value = 0;
      placed.current = 0;
    };
  }, [toStart, anchor]);
  // La dernière carte est partie alors que la rangée était calée sur elle : la voilà calée sur la nouvelle dernière.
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
  const focus = useCallback(
    (index: number, isFocused: boolean, card: CardModel) => {
      if (!isFocused) return;
      anchor.value = index;
      placed.current = index;
      const next = openRowMounted(live.current.mounted, head, index, live.current.total);
      if (next !== live.current.mounted) setMounted(next);
      onItemFocus(index, card);
    },
    [anchor, head, onItemFocus],
  );
  return (
    <ScrollView
      ref={track}
      horizontal
      showsHorizontalScrollIndicator={false}
      style={styles.track}
      contentContainerStyle={{ paddingLeft: inset, paddingRight: TRACK_VIEWPORT - inset - metrics.posterWidth, gap: metrics.gap }}
    >
      {cards.slice(0, Math.min(shown, Math.max(mounted, Math.min(head, cards.length)))).map((card, index) => (
        <RowCard key={card.id} card={card} index={index} opened={opened} anchor={anchor} moved={moved} rowKey={rowKey} metrics={metrics} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onItemFocus={focus} />
      ))}
    </ScrollView>
  );
});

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
});
