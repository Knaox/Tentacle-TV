import { memo, useCallback } from "react";
import { StyleSheet, View, type ListRenderItemInfo } from "react-native";
import Animated, { useAnimatedRef, useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusSection } from "../../focus/FocusSection";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { NATIVE_RING } from "../../focus/nativeRing";
import { mountProfile } from "../../render/mountProfile";
import { useSkin } from "../../skin/SkinProvider";
import { DETAIL_LEFT } from "./detailLayout";
import { EPISODE_CARD, EpisodeCard } from "./EpisodeCard";
import type { EpisodeModel } from "./detailTypes";
import { EpisodeSlots } from "./EpisodeSlots";
import { PassingCell } from "../../rows/PassingCell";

/**
 * Les épisodes d'une saison, en grandes vignettes à l'horizontale. La rangée
 * s'ouvre sur l'épisode à reprendre (ou l'épisode ouvert), calé à gauche ; une
 * saison de 80 épisodes ne monte que ce qui se voit. Pendant le chargement de
 * la saison : des vignettes fantômes, immobiles, à la même hauteur.
 *
 * Contrat : `useSeasonBrowser().episodes` (liste légère, puis sources).
 * Groupe de focus : `detail:episodes` ; vignettes `episode:<i>`.
 */

const GAP = 36;
const STEP = EPISODE_CARD.width + GAP;
/** La fin de la rangée : la marge sûre, et ce que la dernière vignette visée grossit (1,07, depuis son centre). */
const TAIL = TV_STAGE.safe.x + 18;
/** L'image, puis le titre, ce qu'on en sait et deux lignes de résumé (`StillCaption`). */
const RAIL_HEIGHT = EPISODE_CARD.height + 20 + 148.6;

function Ghosts() {
  const { fill } = useSkin();
  const block = { backgroundColor: fill };
  return (
    <View style={styles.ghosts}>
      {[0, 1, 2].map((index) => (
        <View key={index} style={styles.ghost}>
          <View style={[styles.ghostImage, block]} />
          <View style={[styles.ghostLine, block, { width: 360, height: 26 }]} />
          <View style={[styles.ghostLine, block, { width: 150 }]} />
          <View style={[styles.ghostLine, block, { width: 460 }]} />
        </View>
      ))}
    </View>
  );
}

export const EpisodeRail = memo(function EpisodeRail({
  episodes,
  anchorIndex = 0,
  onPlay,
  onLongPress,
}: {
  episodes: EpisodeModel[] | null;
  anchorIndex?: number;
  onPlay?: (episode: EpisodeModel) => void;
  onLongPress?: (episode: EpisodeModel) => void;
}) {
  const last = (episodes?.length ?? 0) - 1;
  const initial = Math.min(Math.max(0, anchorIndex), Math.max(0, last));
  const scrollX = useSharedValue(initial * STEP);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });
  const renderItem = useCallback(
    ({ item, index }: ListRenderItemInfo<EpisodeModel>) => (
      // La dernière n'a pas d'écart après elle : la rangée mesure sa fin sur son bord (`rowReveal`).
      <PassingCell scrollX={scrollX} left={DETAIL_LEFT + index * STEP} style={index === last ? styles.last : styles.item}>
        <EpisodeCard
          episode={item}
          focusKey={`episode:${index}`}
          onPress={onPlay ? () => onPlay(item) : undefined}
          onLongPress={onLongPress ? () => onLongPress(item) : undefined}
        />
      </PassingCell>
    ),
    [onPlay, onLongPress, last, scrollX],
  );
  // Le focus figé du banc ne fait pas défiler la rangée : sur la dernière vignette, elle va d'elle-même à sa fin.
  const list = useAnimatedRef<Animated.FlatList<EpisodeModel>>();
  const forced = useForcedFocusKey();
  const atEnd = last > 0 && forced === `episode:${last}`;
  const toEnd = useCallback(() => list.current?.scrollToEnd({ animated: false }), [list]);

  if (episodes === null) return <Ghosts />;
  // La fenêtre de la liste (`mountProfile`), constante pour la vie du JS.
  const listWindow = mountProfile().episodes;
  if (NATIVE_RING) {
    return (
      <FocusSection focusKey="detail:episodes" rowReveal>
        <EpisodeSlots episodes={episodes} initial={initial} width={EPISODE_CARD.width} gap={GAP} railHeight={RAIL_HEIGHT} tail={TAIL} onPlay={onPlay} onLongPress={onLongPress} />
      </FocusSection>
    );
  }
  return (
    <FocusSection focusKey="detail:episodes" rowReveal>
      <Animated.FlatList
        ref={list}
        onScroll={onScroll}
        scrollEventThrottle={16}
        onContentSizeChange={atEnd ? toEnd : undefined}
        horizontal
        data={episodes}
        keyExtractor={(episode) => episode.id}
        renderItem={renderItem}
        // Le décalage ne compte pas la marge de gauche : l'épisode d'ouverture
        // arrive calé sur la colonne de contenu, pas contre le bord.
        getItemLayout={(_, index) => ({ length: STEP, offset: STEP * index, index })}
        initialScrollIndex={initial > 0 ? initial : undefined}
        initialNumToRender={listWindow.initialNumToRender}
        windowSize={listWindow.windowSize}
        maxToRenderPerBatch={listWindow.maxToRenderPerBatch}
        showsHorizontalScrollIndicator={false}
        style={styles.track}
        contentContainerStyle={styles.content}
      />
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place au cadre du focus et à l'agrandissement.
  track: { overflow: "visible", height: RAIL_HEIGHT, flexGrow: 0 },
  content: { paddingLeft: DETAIL_LEFT, paddingRight: TAIL },
  item: { width: STEP, paddingRight: GAP },
  last: { width: EPISODE_CARD.width },
  ghosts: { flexDirection: "row", gap: GAP, paddingLeft: DETAIL_LEFT, height: RAIL_HEIGHT, overflow: "hidden" },
  ghost: { width: EPISODE_CARD.width, gap: 12 },
  ghostImage: { width: EPISODE_CARD.width, height: EPISODE_CARD.height, borderRadius: EPISODE_CARD.radius, marginBottom: 8 },
  ghostLine: { height: 22, borderRadius: 11 },
});
