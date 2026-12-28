import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import { RoundButton } from "@/kit";
import { useInlineClock } from "../chrome/PlayerStatusBar";
import type { Cast } from "../outputs/useCast";
import type { Pip } from "../outputs/usePip";
import type { PlayerSession } from "../session/playerSession";
import type { SessionView } from "../session/sessionView";
import type { PlayerLayout } from "./screenTokens";
import { DarkButton } from "./chrome/DarkButton";
import { Timeline } from "./chrome/Timeline";
import { Tools, type Tool } from "./chrome/Tools";
import { TopBar } from "./chrome/TopBar";
import { Transport } from "./chrome/Transport";

export type PanelName = "tracks" | "quality" | "episodes";

interface Props {
  layout: PlayerLayout;
  session: PlayerSession;
  view: SessionView;
  line: string | null;
  waiting: boolean;
  cast: Cast;
  pip: Pip;
  airPlay: { active: boolean; pick: (() => void) | null };
  group: { members: number; unread: number; toggle: () => void } | null;
  turn: { turned: boolean; turn: () => void };
  onClose: () => void;
  onPlayPause: () => void;
  onSeekTo: (seconds: number) => void;
  onSeekBy: (delta: number) => void;
  onPrevious?: () => void;
  onNext?: () => void;
  onPanel: (name: PanelName) => void;
  onHold: (held: boolean) => void;
}

/** Les commandes posées sur le film : le haut, le milieu, la barre et ses outils. Tout le reste de l'image reste au doigt. */
export const Hud = memo(function Hud(p: Props) {
  const { t } = useTranslation(["player", "watchTogether"]);
  const { layout, session, view, cast, pip, airPlay, group, turn } = p;
  const { item, state, paused } = view;
  const clock = useInlineClock();
  const send = cast.available ? cast.pick : airPlay.pick;
  const sending = cast.active || airPlay.active;

  const tools: Tool[] = [];
  if (group) {
    tools.push({ key: "group", icon: "users_three-regular", name: `${t("player:mobile.group")} ${group.members}`, label: t("watchTogether:chatOpenAria"), dot: group.unread > 0, onPress: group.toggle });
  }
  if (item?.seriesId) tools.push({ key: "episodes", icon: "stack-regular", name: t("player:panels.episodesTitle"), onPress: () => p.onPanel("episodes") });
  // Aucune piste connue : pas de panneau vide.
  const voices = state?.kept?.audio ?? item?.audioTracks ?? [];
  const texts = state?.kept?.subtitles ?? item?.subtitleTracks ?? [];
  if (voices.length + texts.length > 0) tools.push({
    key: "tracks", icon: "subtitles-regular", name: t(layout.land || layout.pad ? "player:panels.tracksTitle" : "player:mobile.languages"),
    label: t("player:panels.tracksTitle"), onPress: () => p.onPanel("tracks"),
  });
  if ((state?.quality.ladder.length ?? 0) > 0 && !state?.kept) {
    tools.push({ key: "quality", icon: "gear-regular", name: t("player:panels.quality"), onPress: () => p.onPanel("quality") });
  }
  // Couché, rien à tourner — sauf si c'est ce bouton qui a couché l'image : il la redresse.
  if (!layout.pad && (!layout.land || turn.turned)) tools.push({ key: "turn", icon: "device_mobile-regular", name: t("player:mobile.rotate"), turned: !layout.land, onPress: turn.turn });

  return (
    <View pointerEvents="box-none" style={StyleSheet.absoluteFill}>
      <Transport
        layout={layout} paused={paused} waiting={p.waiting} episodes={item?.isEpisode ?? false}
        onPlayPause={p.onPlayPause} onSeekBy={p.onSeekBy} onPrevious={p.onPrevious} onNext={p.onNext}
      />
      <TopBar layout={layout} title={item?.title ?? ""} logo={item?.logoUrl} line={p.line} clock={clock} onClose={p.onClose}>
        {send ? <RoundButton icon="screencast-regular" label={t(sending ? "player:cast.stop" : "player:cast.button")} kind={sending ? "white" : "quiet"} size={44} onPress={send} /> : null}
        {pip.available ? <RoundButton icon="picture_in_picture-regular" label={t("player:pictureInPicture")} kind="quiet" size={44} onPress={pip.enter} /> : null}
      </TopBar>
      <View pointerEvents="box-none" style={[st.bottom, { paddingLeft: layout.left, paddingRight: layout.right, paddingBottom: layout.bottom }]}>
        <LinearGradient pointerEvents="none" colors={["rgba(0, 0, 0, 0)", "rgba(0, 0, 0, 0.82)"]} style={StyleSheet.absoluteFill} />
        {cast.active ? <DarkButton size="small" icon="x-bold" onPress={cast.stop} style={st.stop}>{t("player:cast.stop")}</DarkButton> : null}
        <Timeline clock={session.clock} item={item} target={state?.seekTarget ?? null} pad={layout.pad} onSeek={p.onSeekTo} onHold={p.onHold} />
        <Tools tools={tools} layout={layout} />
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  bottom: { position: "absolute", left: 0, right: 0, bottom: 0, paddingTop: 50 },
  stop: { alignSelf: "center", marginBottom: 14 },
});
