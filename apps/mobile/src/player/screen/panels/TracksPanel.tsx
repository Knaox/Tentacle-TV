import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchTrack } from "@tentacle-tv/core/generated/PlaybackWatchTrack";
import { OptionRow } from "@/kit";
import type { PlayerSession } from "../../session/playerSession";
import type { SessionView } from "../../session/sessionView";
import { PanelChoices, PanelTitle, PlayerPanel } from "./PlayerPanel";

interface Props {
  visible: boolean;
  onClose: () => void;
  session: PlayerSession;
  view: SessionView;
}

/** Les pistes : la voix, puis les sous-titres. Un choix s'entend ou se lit tout de suite, le panneau reste ouvert. */
export const TracksPanel = memo(function TracksPanel({ visible, onClose, session, view }: Props) {
  const { t } = useTranslation("player");
  const { state, item } = view;
  const kept = state?.kept ?? null;
  const audio = kept?.audio ?? item?.audioTracks ?? [];
  const subtitles = kept?.subtitles ?? item?.subtitleTracks ?? [];
  const audioOn = kept ? kept.audioOn : state?.audio ?? null;
  const subtitleOn = kept ? kept.subtitleOn : state?.subtitle ?? null;
  const row = (track: PlaybackWatchTrack, rank: number, on: boolean, pick: () => void) => (
    <OptionRow
      key={track.index} on={on} onPress={pick}
      title={track.line?.title ?? track.label ?? t("trackFallback", { index: rank + 1 })} note={track.line?.meta ?? undefined}
    />
  );
  return (
    <PlayerPanel visible={visible} onClose={onClose} title={t("panels.audio")}>
      <PanelChoices>
        {audio.map((track, rank) => row(track, rank, track.index === audioOn, () => session.gesture({ kind: "audio", index: track.index })))}
      </PanelChoices>
      <PanelTitle later>{t("panels.subtitles")}</PanelTitle>
      <PanelChoices>
        <OptionRow title={t("panels.subtitlesOff")} on={subtitleOn === null} onPress={() => session.gesture({ kind: "subtitle", index: null })} />
        {subtitles.map((track, rank) => row(track, rank, track.index === subtitleOn, () => session.gesture({ kind: "subtitle", index: track.index })))}
      </PanelChoices>
    </PlayerPanel>
  );
});
