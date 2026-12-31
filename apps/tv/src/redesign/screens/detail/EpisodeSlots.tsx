import { memo, useCallback, useMemo, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { CullingTrack } from "../../rows/CullingTrack";
import { UNDER_RAIL } from "../../rows/underRail";
import { SILENT_SCROLL_MS, useRowSlots } from "../../rows/useRowSlots";
import { DETAIL_LEFT } from "./detailLayout";
import { RowFocusProvider } from "./DetailStage";
import type { EpisodeModel } from "./detailTypes";
import { EpisodeCard } from "./EpisodeCard";

/**
 * Les épisodes d'une saison, sur Android TV : la rangée d'`EpisodeRail`, dont les
 * vues se RECYCLENT (`useRowSlots`, comme les autres rangées). Une liste
 * virtualisée monte la suite d'après son défilement, avec un temps de retard :
 * une flèche tenue la rattrapait, et le focus s'arrêtait devant une place vide.
 */
export const EpisodeSlots = memo(function EpisodeSlots({ episodes, initial, width, gap, railHeight, tail, onPlay, onLongPress }: {
  episodes: EpisodeModel[];
  /** L'épisode sur lequel la rangée s'ouvre, calé à gauche. */
  initial: number;
  width: number;
  gap: number;
  railHeight: number;
  tail: number;
  onPlay?: (episode: EpisodeModel) => void;
  onLongPress?: (episode: EpisodeModel) => void;
}) {
  const step = width + gap;
  const seen = Math.ceil((1920 - DETAIL_LEFT) / step);
  // Ouverte sur son début, la rangée ne monte que ce qui se voit, tant que le focus n'y est pas entré.
  const [entered, setEntered] = useState(initial > 0);
  const { indexes, slot, goTo } = useRowSlots("detail:episodes", episodes, seen, entered ? Infinity : seen + 1, initial);
  const onFocus = useCallback((index: number, id: string) => {
    setEntered(true);
    goTo(index, id);
  }, [goTo]);
  const [opening] = useState(() => ({ x: initial * step, y: 0 }));
  const content = useMemo(() => ({ paddingLeft: DETAIL_LEFT, paddingRight: tail }), [tail]);
  return (
    <ScrollView
      horizontal
      contentOffset={opening}
      scrollEventThrottle={SILENT_SCROLL_MS}
      showsHorizontalScrollIndicator={false}
      style={[styles.track, { height: railHeight }]}
      contentContainerStyle={content}
    >
      <CullingTrack gap={0} underRail={UNDER_RAIL} style={{ width: episodes.length * step - gap, height: railHeight }}>
        {indexes.map((index) => (
          <EpisodeSlot key={slot(index)} episode={episodes[index]} index={index} left={index * step} width={width} onFocus={onFocus} onPlay={onPlay} onLongPress={onLongPress} />
        ))}
      </CullingTrack>
    </ScrollView>
  );
});

/** Une place de la rangée, et l'épisode qu'elle montre. */
const EpisodeSlot = memo(function EpisodeSlot({ episode, index, left, width, onFocus, onPlay, onLongPress }: {
  episode: EpisodeModel;
  index: number;
  left: number;
  width: number;
  onFocus: (index: number, id: string) => void;
  onPlay?: (episode: EpisodeModel) => void;
  onLongPress?: (episode: EpisodeModel) => void;
}) {
  const press = useCallback(() => onPlay?.(episode), [onPlay, episode]);
  const hold = useCallback(() => onLongPress?.(episode), [onLongPress, episode]);
  const focus = useCallback(() => onFocus(index, episode.id), [onFocus, index, episode.id]);
  return (
    <View collapsable={false} style={[styles.cell, { left, width }]}>
      <RowFocusProvider value={focus}>
        <EpisodeCard episode={episode} focusKey={`episode:${index}`} onPress={onPlay ? press : undefined} onLongPress={onLongPress ? hold : undefined} />
      </RowFocusProvider>
    </View>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place au cadre du focus.
  track: { overflow: "visible", flexGrow: 0 },
  cell: { position: "absolute", top: 0 },
});
