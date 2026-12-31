import { memo, useCallback, useLayoutEffect, useMemo, useRef } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { OPEN_CARD_MOTION, OPEN_CARD_PAST_OPACITY, openRowHead, rowSlotCount, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { useMotionMs } from "../motion/nativeMotion";
import { CullingTrack, type TrackHandle } from "../rows/CullingTrack";
import { SILENT_SCROLL_MS, useRowSlots } from "../rows/useRowSlots";
import { TRACK_VIEWPORT, type OpenTrackProps } from "./openTrackTypes";
import { SlotCard } from "./SlotCard";

/** Combien de cartes la piste peut monter : ses vues, qui se recyclent ensuite. */
export const openTrackLimit = (total: number, metrics: OpenCardMetrics, inset: number): number => rowSlotCount(openRowHead(metrics, inset), total);

/**
 * La PISTE d'une rangée à cartes qui s'ouvrent, sur Android TV — la même rangée
 * que `OpenTrack.tsx`, faite pour une flèche tenue :
 *
 * - ses vues se RECYCLENT (tv-core `cards/rowSlots`) : une carte garde la place
 *   absolue de son rang, et la vue qui sort d'un bout sert à celle qui entre par
 *   l'autre ; un pas ne change le titre que d'une vue, hors de l'écran, et n'en
 *   crée aucune ;
 * - ce qui bouge est joué par la piste native (`TentacleCullTrack` →
 *   `OpenRowMotion`) : les cartes passées qui s'effacent, les suivantes que la
 *   carte ouverte pousse, le bord de son cadre. Un pas du focus ne passe ni par
 *   React ni par Reanimated.
 */
export const OpenTrack = memo(function OpenTrack({ rowKey, cards, shown, metrics, inset, toStart, onItemFocus, onPressCard, onLongPressCard }: OpenTrackProps) {
  const scroller = useRef<ScrollView>(null);
  const track = useRef<TrackHandle>(null);
  const head = openRowHead(metrics, inset);
  const { indexes, slot, goTo, rewind } = useRowSlots(rowKey, cards, head, shown);
  useLayoutEffect(() => {
    toStart.current = () => {
      scroller.current?.scrollTo({ x: 0, y: 0, animated: false });
      track.current?.rewind();
      rewind();
    };
  }, [toStart, rewind]);
  // Ces vues servaient à une autre rangée : la piste revient à son début, avant l'image.
  const drawn = useRef(rowKey);
  useLayoutEffect(() => {
    if (drawn.current === rowKey) return;
    drawn.current = rowKey;
    toStart.current();
  }, [rowKey, toStart]);
  const focus = useCallback(
    (index: number, card: CardModel) => {
      goTo(index, card.id);
      onItemFocus(index, card);
    },
    [goTo, onItemFocus],
  );
  const { step, gap, height, posterWidth, openWidth } = metrics;
  const openMs = useMotionMs(OPEN_CARD_MOTION.openMs);
  const pastMs = useMotionMs(OPEN_CARD_MOTION.pastMs);
  const open = useMemo(() => ({ pastOpacity: OPEN_CARD_PAST_OPACITY, pastMs, shift: openWidth - posterWidth, openMs }), [pastMs, openMs, openWidth, posterWidth]);
  return (
    <ScrollView
      ref={scroller}
      horizontal
      showsHorizontalScrollIndicator={false}
      // Personne n'écoute son défilement : un évènement par image réveillait le fil JavaScript pour rien.
      scrollEventThrottle={SILENT_SCROLL_MS}
      style={styles.track}
      contentContainerStyle={{ paddingLeft: inset, paddingRight: TRACK_VIEWPORT - inset - posterWidth }}
    >
      <CullingTrack ref={track} gap={0} open={open} style={{ width: cards.length * step - gap, height }}>
        {indexes.map((index) => (
          <SlotCard key={slot(index)} card={cards[index]} index={index} rowKey={rowKey} metrics={metrics} track={track} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onFocusCard={focus} />
        ))}
      </CullingTrack>
    </ScrollView>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place à la carte ouverte et à son cadre.
  track: { overflow: "visible", flexGrow: 0 },
});
