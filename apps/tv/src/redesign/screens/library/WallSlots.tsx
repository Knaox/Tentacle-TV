import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { GRID_END_REACHED_SCREENS, GRID_KEY_PREFIX, gridIndexOf, PAGE_SLOT_COUNT, pageSlotsAt, rankOfSlot } from "@tentacle-tv/tv-core";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { SILENT_SCROLL_MS } from "../../rows/useRowSlots";
import { GRID_GAP, lineHeight, lineStride, posterWidth } from "./gridGeometry";
import { useGridLines } from "./gridLines";
import { createGridMotion } from "./gridMotion";
import { useGridSettleSignals } from "./gridSettlePort";
import { frozenWallOffset, WALL, wallViewport } from "./wallLayout";
import { WallLine, type WallCard, type WallLinesProps } from "./WallLine";

/**
 * Les lignes d'un mur, sur Android TV : sept, qui se RECYCLENT en suivant le FOCUS
 * (tv-core `cards/pageSlots`, comme les rangées d'une bibliothèque). Une liste
 * virtualisée monte ses lignes d'après son défilement, donc après lui : une flèche
 * tenue trouvait la ligne suivante absente, et le mur descendait au rythme des
 * montages au lieu de celui de la télécommande.
 *
 * Personne n'écoute son défilement : le mur est posé quand le focus l'est.
 */
export function WallSlots({ cards, rainbow, columns: forced, focusPrefix = GRID_KEY_PREFIX, onPressCard, onLongPressCard, onFocusCard, onSettled, onEndReached }: WallLinesProps) {
  const metrics = useCardMetrics();
  const columns = forced ?? metrics.gridColumns;
  const width = posterWidth(columns);
  const height = lineHeight(width);
  const stride = lineStride(width);
  const lines = useGridLines(cards, columns);
  const total = lines.length;

  const at = useRef(-1);
  const [followed, setSlots] = useState(() => pageSlotsAt(null, -1, total));
  const { start, end } = pageSlotsAt(followed, Math.min(at.current, total - 1), total);
  const live = useRef(total);
  live.current = total;
  // Une fois par image, à la ligne du moment : un fil JavaScript en retard rattrape la flèche d'un coup.
  const frame = useRef<number | null>(null);
  const follow = useCallback(() => {
    frame.current ??= requestAnimationFrame(() => {
      frame.current = null;
      setSlots((before) => pageSlotsAt(before, at.current, live.current));
    });
  }, []);
  useEffect(() => () => {
    if (frame.current !== null) cancelAnimationFrame(frame.current);
  }, []);

  const motion = useMemo(() => createGridMotion(), []);
  useEffect(() => () => motion.dispose(), [motion]);
  const window = useMemo(() => ({ firstLineTop: WALL.padTop, viewport: wallViewport(rainbow) }), [rainbow]);
  useGridSettleSignals(motion, stride, window);
  const visited = useRef<number | null>(null);
  useEffect(() => motion.onSettled(() => {
    const index = visited.current;
    visited.current = null;
    if (index !== null) onSettled?.(index);
  }), [motion, onSettled]);

  // La suite des titres, à trois écrans de la fin.
  const nearEnd = Math.ceil((GRID_END_REACHED_SCREENS * wallViewport(rainbow)) / stride);
  const focusCard = useCallback((card: WallCard, index: number) => {
    visited.current = index;
    motion.focused();
    onFocusCard?.(card, index);
    const line = Math.floor(index / columns);
    if (line === at.current) return;
    at.current = line;
    follow();
    if (line >= live.current - nearEnd) onEndReached?.();
  }, [motion, onFocusCard, columns, follow, nearEnd, onEndReached]);

  // Focus FIGÉ du banc : le mur se pose là où le focus le mènerait.
  const scroller = useRef<ScrollView>(null);
  const frozen = useForcedFocusKey();
  const frozenLine = frozen === null ? null : gridIndexOf(frozen, focusPrefix);
  useEffect(() => {
    if (frozenLine === null) return;
    at.current = Math.floor(frozenLine / columns);
    follow();
    scroller.current?.scrollTo({ y: frozenWallOffset({ line: at.current, lines: total, height, stride, rainbow }), animated: false });
  }, [frozenLine, columns, follow, total, height, stride, rainbow]);

  return (
    <ScrollView ref={scroller} showsVerticalScrollIndicator={false} scrollEventThrottle={SILENT_SCROLL_MS} style={styles.fill}>
      <View style={{ height: WALL.padTop + total * stride - GRID_GAP + WALL.padBottom }}>
        {Array.from({ length: Math.min(PAGE_SLOT_COUNT, total) }, (_, slot) => {
          const line = rankOfSlot(slot, start);
          if (line >= end) return null;
          return (
            <View key={slot} collapsable={false} style={[styles.line, { top: WALL.padTop + line * stride }]}>
              <WallLine
                line={lines[line]}
                index={line}
                width={width}
                height={height}
                radius={metrics.poster.radius}
                focusPrefix={focusPrefix}
                onPressCard={onPressCard}
                onLongPressCard={onLongPressCard}
                onFocusCard={focusCard}
              />
            </View>
          );
        })}
      </View>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
  line: { position: "absolute", left: WALL.bleed, right: WALL.bleed },
});
