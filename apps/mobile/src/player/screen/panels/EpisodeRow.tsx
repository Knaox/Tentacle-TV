import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlaybackEpisodesRow } from "@tentacle-tv/core/generated/PlaybackEpisodesRow";
import { Gutter, Picture, PictureProgress, Press, SeenMark, Txt } from "@/kit";

/** Une hauteur pour toutes : la liste s'ouvre droit sur l'épisode en lecture. Un titre d'une ligne, son état, deux de résumé. */
export const EPISODE_ROW = 104;

/** Un épisode : son image et où il en est, son titre, ce qu'il raconte. */
export const EpisodeRow = memo(function EpisodeRow({ episode, height, onPick }: { episode: PlaybackEpisodesRow; height: number; onPick: (episode: PlaybackEpisodesRow) => void }) {
  const { t } = useTranslation("player");
  const { number, title, code, imageUrl, progressPercent, watched, playing, remainingMinutes, runtime, overview } = episode;
  const name = number !== null ? `${number}. ${title}` : title || code;
  const state = playing ? t("panels.nowPlaying")
    : watched ? t("episodeBrowser.watched")
    : remainingMinutes !== null ? t("episodeBrowser.remaining", { count: remainingMinutes }) : runtime;
  return (
    <Gutter style={{ height }}>
      <Press label={[name, state].filter(Boolean).join(", ")} state={{ selected: playing }} onPress={() => onPick(episode)} scale={0.985} style={st.episode}>
        <View style={st.picture}>
          <Picture source={imageUrl} shape="wide" name={name}>
            {watched ? <SeenMark /> : progressPercent !== null ? <PictureProgress value={progressPercent / 100} /> : null}
          </Picture>
        </View>
        <View style={st.words}>
          <Txt kind="strong" tone={playing ? "key" : "ink"} lines={overview ? 1 : 2}>{name}</Txt>
          {state ? <Txt kind="cardNote" tone="ink2" num lines={1}>{state}</Txt> : null}
          {overview ? <Txt kind="note" tone="ink3" lines={2}>{overview}</Txt> : null}
        </View>
      </Press>
    </Gutter>
  );
});

const st = StyleSheet.create({
  episode: { flexDirection: "row", gap: 14, alignItems: "flex-start" },
  picture: { width: 132 },
  words: { flex: 1, gap: 2 },
});
