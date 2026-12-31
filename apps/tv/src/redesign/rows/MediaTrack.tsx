import { memo, useLayoutEffect, useRef } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { MediaRowCard } from "./MediaRowCard";
import type { MediaTrackProps } from "./mediaTrackTypes";
import { PassingCell } from "./PassingCell";

/**
 * La piste d'une rangée de cartes, sur Apple TV : toutes ses cartes, dans le flux
 * de ce qui défile. `MediaTrack.android.tsx` : la même rangée, dont les vues se
 * recyclent.
 */
/** Combien de cartes la piste peut monter : toutes, peu à peu. */
export const mediaTrackLimit = (total: number, _seen: number): number => total;

export const MediaTrack = memo(function MediaTrack({ rowKey, cards, shown, variant, width, inset, underRail, recycleCards, toStart, onPressCard, onLongPressCard, onItemFocus }: MediaTrackProps) {
  const track = useRef<Animated.ScrollView>(null);
  // Où en est la rangée : ses cartes s'effacent en passant sous la barre.
  const scrollX = useSharedValue(0);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });
  useLayoutEffect(() => {
    toStart.current = () => track.current?.scrollTo({ x: 0, y: 0, animated: false });
  }, [toStart]);
  return (
    <Animated.ScrollView
      ref={track}
      horizontal
      onScroll={underRail ? onScroll : undefined}
      scrollEventThrottle={16}
      showsHorizontalScrollIndicator={false}
      style={styles.track}
      contentContainerStyle={[styles.content, { paddingLeft: inset, paddingRight: TV_STAGE.safe.x }]}
    >
      {cards.slice(0, shown).map((card, index) => {
        const key = recycleCards ? index : card.id;
        const cell = <MediaRowCard key={key} card={card} index={index} rowKey={rowKey} variant={variant} width={width} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onItemFocus={onItemFocus} />;
        if (!underRail) return cell;
        return <PassingCell key={key} scrollX={scrollX} left={inset + index * (width + TV_STAGE.row.gap)}>{cell}</PassingCell>;
      })}
    </Animated.ScrollView>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place au cadre blanc des cartes.
  track: { overflow: "visible" },
  content: { gap: TV_STAGE.row.gap },
});
