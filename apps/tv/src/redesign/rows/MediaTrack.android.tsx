import { memo, useCallback, useLayoutEffect, useRef } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { rowSlotCount } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { CullingTrack } from "./CullingTrack";
import { MediaRowCard } from "./MediaRowCard";
import type { MediaTrackProps } from "./mediaTrackTypes";
import { UNDER_RAIL } from "./underRail";
import { SILENT_SCROLL_MS, useRowSlots } from "./useRowSlots";

/**
 * La piste d'une rangée de cartes, sur Android TV — la même rangée que
 * `MediaTrack.tsx`, faite pour une flèche tenue : ses vues se RECYCLENT
 * (`useRowSlots`), chaque carte à la place absolue de son rang ; ce qui passe sous
 * la barre repliée s'efface sans évènement de défilement ni valeur animée
 * (`TentacleCullTrack` → `UnderRailFade`).
 */
const GAP = TV_STAGE.row.gap;

/** Combien de cartes la piste peut monter : ses vues, qui se recyclent ensuite. `seen` : ce que l'écran en montre. */
export const mediaTrackLimit = (total: number, seen: number): number => rowSlotCount(seen, total);

export const MediaTrack = memo(function MediaTrack({ rowKey, cards, shown, head, variant, width, height, inset, underRail, toStart, onPressCard, onLongPressCard, onItemFocus }: MediaTrackProps) {
  const scroller = useRef<ScrollView>(null);
  const { indexes, slot, goTo, rewind } = useRowSlots(rowKey, cards, head, shown);
  useLayoutEffect(() => {
    toStart.current = () => {
      scroller.current?.scrollTo({ x: 0, y: 0, animated: false });
      rewind();
    };
  }, [toStart, rewind]);
  const focus = useCallback(
    (index: number, focused: boolean, card: CardModel) => {
      if (focused) goTo(index, card.id);
      onItemFocus(index, focused, card);
    },
    [goTo, onItemFocus],
  );
  const step = width + GAP;
  return (
    <ScrollView
      ref={scroller}
      horizontal
      scrollEventThrottle={SILENT_SCROLL_MS}
      showsHorizontalScrollIndicator={false}
      style={styles.track}
      contentContainerStyle={{ paddingLeft: inset, paddingRight: TV_STAGE.safe.x }}
    >
      <CullingTrack gap={0} underRail={underRail ? UNDER_RAIL : undefined} style={{ width: cards.length * step - GAP, height }}>
        {indexes.map((index) => (
          <View key={slot(index)} collapsable={false} style={[styles.cell, { left: index * step, width }]}>
            <MediaRowCard card={cards[index]} index={index} rowKey={rowKey} variant={variant} width={width} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onItemFocus={focus} />
          </View>
        ))}
      </CullingTrack>
    </ScrollView>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place au cadre blanc des cartes.
  track: { overflow: "visible" },
  cell: { position: "absolute", top: 0 },
});
