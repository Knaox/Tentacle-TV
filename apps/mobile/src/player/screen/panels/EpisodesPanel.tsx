import { memo, useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, View, useWindowDimensions, type FlatList } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { PlaybackEpisodesRow } from "@tentacle-tv/core/generated/PlaybackEpisodesRow";
import type { PlaybackEpisodesSeason } from "@tentacle-tv/core/generated/PlaybackEpisodesSeason";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { Bone, Button, Gutter, Txt, useKitSize } from "@/kit";
import { Sheet, SheetGuard, useSheetScroll } from "@/kit/shell";
import { EPISODE_ROW, EpisodeRow } from "./EpisodeRow";
import { TitleMark } from "../chrome/TitleMark";
import { SeasonChips } from "./SeasonChips";

interface Props {
  visible: boolean;
  onClose: () => void;
  item: PlaybackWatchItem;
  onPick: (itemId: string) => void;
}

/** Les épisodes de la série : les saisons en puces, puis chacun avec son image, où il en est, ce qu'il raconte. */
export const EpisodesPanel = memo(function EpisodesPanel({ visible, onClose, item, onPick }: Props) {
  const { t } = useTranslation("player");
  return (
    <Sheet visible={visible} onClose={onClose} placement="side" label={t("panels.episodesTitle")}>
      <Episodes item={item} onClose={onClose} onPick={onPick} />
    </Sheet>
  );
});

/** Montée avec la feuille : rien ne se demande tant qu'on ne l'ouvre pas. */
function Episodes({ item, onClose, onPick }: Omit<Props, "visible">) {
  const { t } = useTranslation("player");
  const [season, setSeason] = useState<string | null>(null);
  const { seriesId, seasonId, itemId } = item;
  const { pad } = useKitSize();
  // Un autre épisode s'ouvre : le panneau revient à SA saison.
  useEffect(() => setSeason(null), [itemId]);
  const panel = useCoreQuery(seriesId
    ? { domain: "playback", type: "watchEpisodes", seriesId, seasonId: season, playingItemId: itemId, playingSeasonId: seasonId, overviews: true }
    : null);
  // Une autre saison se charge : ses puces restent, seule la liste attend.
  const seasons = useRef<readonly PlaybackEpisodesSeason[]>([]);
  if (panel.data) seasons.current = panel.data.seasons;
  const shown = panel.data?.seasonId ?? season ?? seasonId ?? "";
  const nameOf = ({ number, ownName, name }: PlaybackEpisodesSeason) =>
    ownName ?? (number === 0 ? t("mobile.special") : number !== null ? t("mobile.season", { number }) : name);
  const pick = useCallback((episode: PlaybackEpisodesRow) => {
    onClose();
    if (!episode.playing) onPick(episode.itemId);
  }, [onClose, onPick]);
  return (
    <>
      <Gutter style={st.head}>
        <TitleMark title={item.title} logo={item.logoUrl} size="section" height={pad ? 52 : 44} max={pad ? 260 : 220} style={st.title} />
        {seasons.current.length > 1 ? (
          <SeasonChips seasons={seasons.current.map((one) => ({ key: one.id, label: nameOf(one) }))} value={shown} onChange={setSeason} label={t("panels.episodesTitle")} />
        ) : null}
      </Gutter>
      {panel.status === "ready" ? <List key={shown} episodes={panel.data.episodes} onPick={pick} /> : (
        <Gutter style={st.waiting}>
          {panel.status === "refused" ? (
            <View style={st.refused}>
              <Txt tone="ink2">{t("mobile.episodesFailed")}</Txt>
              <Button size="small" onPress={panel.reload}>{t("retry")}</Button>
            </View>
          ) : [0, 1, 2, 3].map((rank) => <Bone key={rank} height={74} radius={12} rank={rank} style={st.bone} />)}
        </Gutter>
      )}
    </>
  );
}

/** La saison, ouverte sur l'épisode en lecture. Trois cents épisodes ne coûtent que ceux qui se voient. */
function List({ episodes, onPick }: { episodes: readonly PlaybackEpisodesRow[]; onPick: (episode: PlaybackEpisodesRow) => void }) {
  const list = useRef<FlatList<PlaybackEpisodesRow>>(null);
  const onScroll = useSheetScroll();
  // Le texte grandit avec le réglage du système, jusqu'où le kit le laisse aller.
  const row = Math.round(EPISODE_ROW * Math.min(1.35, Math.max(1, useWindowDimensions().fontScale)));
  const playing = Math.max(0, episodes.findIndex((episode) => episode.playing));
  const placed = useRef(false);
  const place = useCallback(() => {
    if (placed.current) return;
    placed.current = true;
    // Par un vrai défilement : la feuille doit savoir que la liste n'est plus en haut, sinon elle prendrait le doigt.
    if (playing > 0) list.current?.scrollToOffset({ offset: Math.max(0, playing * row - row / 2), animated: false });
  }, [playing, row]);
  return (
    <SheetGuard>
      <Animated.FlatList
        ref={list}
        data={episodes as PlaybackEpisodesRow[]}
        keyExtractor={(episode) => episode.itemId}
        renderItem={({ item }) => <EpisodeRow episode={item} height={row} onPick={onPick} />}
        getItemLayout={(_data, index) => ({ length: row, offset: row * index, index })}
        initialNumToRender={Math.min(12, playing + 6)}
        windowSize={7}
        onContentSizeChange={place}
        onScroll={onScroll}
        scrollEventThrottle={16}
        bounces={false}
        overScrollMode="never"
        showsVerticalScrollIndicator={false}
        style={st.list}
        contentContainerStyle={st.content}
      />
    </SheetGuard>
  );
}

const st = StyleSheet.create({
  head: { paddingTop: 14, paddingBottom: 12, gap: 6 },
  title: { marginBottom: 8 },
  waiting: { paddingBottom: 26 },
  refused: { gap: 12, alignItems: "flex-start", paddingVertical: 10 },
  bone: { marginBottom: 16 },
  list: { flexShrink: 1 },
  content: { paddingBottom: 26 },
});
