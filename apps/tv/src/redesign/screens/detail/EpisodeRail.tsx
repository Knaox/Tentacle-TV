import { memo, useCallback } from "react";
import { FlatList, StyleSheet, View, type ListRenderItemInfo } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusSection } from "../../focus/FocusSection";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { useRowFocus } from "../../motion/useRowRecede";
import { mountProfile } from "../../render/mountProfile";
import { useSkin } from "../../skin/SkinProvider";
import { DETAIL_LEFT } from "./DetailSection";
import { EPISODE_CARD, EpisodeCard } from "./EpisodeCard";
import type { EpisodeModel } from "./detailTypes";

/**
 * Les épisodes d'une saison, en grandes vignettes à l'horizontale. La
 * rangée s'ouvre sur l'épisode à reprendre (ou l'épisode ouvert), calé à
 * gauche ; une saison de 80 épisodes ne monte que ce qui se voit. Quand une
 * vignette a le focus, ses voisines reculent. Pendant le chargement de la
 * saison : des vignettes fantômes, immobiles.
 *
 * Contrat : `useSeasonBrowser().episodes` (liste légère, puis sources),
 * `useSeriesWatchState` (le badge), `resolveCardMarkers` (vu, jauge).
 * Groupe de focus : `detail:episodes` ; vignettes `episode:<i>`.
 */

const GAP = 36;
const STEP = EPISODE_CARD.width + GAP;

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
  onFocusChange,
}: {
  episodes: EpisodeModel[] | null;
  anchorIndex?: number;
  onPlay?: (episode: EpisodeModel) => void;
  onLongPress?: (episode: EpisodeModel) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const forced = useForcedFocusKey();
  const forcedIndex = forced?.startsWith("episode:") ? Number(forced.slice(8)) : null;
  // Le recul des voisines passe par une valeur partagée : un pas du focus ne
  // redessine ni la liste ni ses vignettes.
  const { row, onItemFocusChange } = useRowFocus(forced !== null, forcedIndex);

  const renderItem = useCallback(
    ({ item, index }: ListRenderItemInfo<EpisodeModel>) => (
      <View style={styles.item}>
        <EpisodeCard
          episode={item}
          focusKey={`episode:${index}`}
          place={{ row, index }}
          onPress={onPlay ? () => onPlay(item) : undefined}
          onLongPress={onLongPress ? () => onLongPress(item) : undefined}
          onFocusChange={(focused) => {
            onItemFocusChange(index, focused);
            onFocusChange?.(focused);
          }}
        />
      </View>
    ),
    [row, onItemFocusChange, onPlay, onLongPress, onFocusChange],
  );

  if (episodes === null) return <Ghosts />;
  // La fenêtre de la liste (`mountProfile`), constante pour la vie du JS.
  const listWindow = mountProfile().episodes;
  const initial = Math.min(Math.max(0, anchorIndex), Math.max(0, episodes.length - 1));
  return (
    <FocusSection focusKey="detail:episodes">
      <FlatList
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
  track: { overflow: "visible" },
  content: { paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x - GAP, paddingTop: 22, paddingBottom: 30 },
  item: { width: STEP, paddingRight: GAP },
  ghosts: { flexDirection: "row", gap: GAP, paddingLeft: DETAIL_LEFT, paddingTop: 22, paddingBottom: 30 },
  ghost: { width: EPISODE_CARD.width, gap: 12 },
  ghostImage: { width: EPISODE_CARD.width, height: EPISODE_CARD.height, borderRadius: EPISODE_CARD.radius, marginBottom: 8 },
  ghostLine: { height: 22, borderRadius: 11 },
});
