import { useCallback, useEffect, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { PlaybackOverlayGesture } from "@tentacle-tv/core/generated/PlaybackOverlayGesture";
import { springTo } from "@/kit/motion";
import { Appear } from "./chrome/Appear";
import { PassageButton } from "./chrome/PassageButton";
import { TapLayer } from "./chrome/TapLayer";
import { Hud, type PanelName } from "./Hud";
import { NoticeCard } from "./notices/NoticeCard";
import { usePlayerNotice } from "./notices/usePlayerNotice";
import { CastPage } from "./pages/CastPage";
import { EndPage } from "./pages/EndPage";
import { OpeningPage } from "./pages/OpeningPage";
import { ProblemPage } from "./pages/ProblemPage";
import { StillWatchingPage } from "./pages/StillWatchingPage";
import { EpisodesPanel } from "./panels/EpisodesPanel";
import { QualityPanel } from "./panels/QualityPanel";
import { TracksPanel } from "./panels/TracksPanel";
import type { PlayerLayout } from "./screenTokens";
import { useByline } from "./useByline";
import { useControls } from "./useControls";
import type { PlayerParts } from "./usePlayer";
import { useQualityWhy } from "./useQualityWhy";
import { useLasting, WaitingMark } from "./WaitingMark";

interface Props {
  player: PlayerParts;
  layout: PlayerLayout;
  group: { members: number; unread: number; toggle: () => void } | null;
  groupLayers: (controls: boolean) => ReactNode;
  turn: { turned: boolean; turn: () => void };
  /** Les commandes paraissent ou se retirent : la barre d'état les suit. */
  onControls: (shown: boolean) => void;
}

/**
 * Tout ce qui se pose sur l'image, du dessous au dessus : le décor d'une diffusion, le doigt, les commandes, ce que le moteur
 * propose, un avis, puis les pages qui prennent tout l'écran (l'attente, la question, la fin, l'échec).
 */
export function PlayerLayers({ player, layout, group, groupLayers, turn, onControls }: Props) {
  const { t } = useTranslation("player");
  const { session, view, cast, pip, airPlay, problem, finished } = player;
  const { item, state, overlay, presence, paused, started } = view;
  const line = useByline(item, state?.kept != null);
  const finishedLine = useByline(finished);
  const [panel, setPanel] = useState<PanelName | null>(null);
  const [held, setHeld] = useState(false);
  const closePanel = useCallback(() => setPanel(null), []);

  // Leur temps ne court pas pendant l'ouverture : on les voit à la première image, avec le nom du film.
  const controls = useControls(session, item?.itemId ?? null, paused || panel !== null || held || cast.active || !started);
  const { shown, wake, toggle } = controls;
  useEffect(() => onControls(shown), [shown, onControls]);

  const card = overlay?.overlay ?? { kind: "none" as const };
  // La page qui prend l'écran, c'est le moteur qui le dit ; la séance fermée ou pas encore ouverte, il n'y en a pas d'autre.
  const covering = state?.screen ? state.screen.page : "opening";
  const last = covering === "next" && card.kind === "nextCard";
  const page = problem !== null || finished !== null || covering !== null || !started;
  const seeking = state?.waiting?.kind === "seek";
  // Le flux est perdu, le film attend le serveur : la roue tourne jusqu'à ce qu'il reparte.
  const lost = state?.silenced === true;
  const waiting = useLasting(started && (lost || (!paused && (view.buffering || seeking))));
  const notice = usePlayerNotice(session, view);
  const why = useQualityWhy(state?.quality.drop ?? null);

  const playPause = useCallback(() => { session.askPaused(!session.read().paused); wake(); }, [session, wake]);
  const seekBy = useCallback((delta: number) => { session.seekBy(delta); wake(); }, [session, wake]);
  const seekTo = useCallback((seconds: number) => { session.seekTo(seconds); wake(); }, [session, wake]);
  const onOverlay = useCallback((gesture: PlaybackOverlayGesture) => session.gesture({ kind: "overlay", gesture }), [session]);

  if (problem) return <ProblemPage layout={layout} problem={problem} item={item} onAction={player.act} onClose={player.leave} />;
  if (finished) {
    return (
      <EndPage
        layout={layout} item={finished} line={finishedLine} next={finished.nextEpisode} countdown={null}
        onNext={() => { if (finished.nextEpisode) player.go(finished.nextEpisode.itemId); }} onStay={noop} onAgain={player.again} onDone={player.leave}
      />
    );
  }
  const hud = !page && (shown || cast.active);
  return (
    <>
      {cast.active || (airPlay.active && started) ? <CastPage layout={layout} item={item} said={saidOf()} /> : null}
      {page ? null : <TapLayer width={layout.width} onTap={cast.active ? wake : toggle} onSeekBy={seekBy} />}
      {!page && !hud ? <WaitingMark layout={layout} turning={waiting} slow={false} /> : null}
      <Appear when={hud} style={StyleSheet.absoluteFill}>
        <Hud
          layout={layout} session={session} view={view} line={line} waiting={waiting} cast={cast} pip={pip} airPlay={airPlay} group={group} turn={turn}
          onClose={player.leave} onPlayPause={playPause} onSeekTo={seekTo} onSeekBy={seekBy} onPrevious={player.previous} onNext={player.next}
          onPanel={setPanel} onHold={setHeld}
        />
      </Appear>
      {!page && state?.waiting?.kind === "seek" && state.waiting.slow ? <WaitingMark layout={layout} turning={false} slow /> : null}
      {!page && !held && card.kind !== "none" ? (
        <Above layout={layout} raised={hud}><PassageButton overlay={card} next={item?.nextEpisode ?? null} tight={hud && layout.land && !layout.pad} onGesture={onOverlay} /></Above>
      ) : null}
      {!page && notice ? (
        <View pointerEvents="box-none" style={[st.notice, { top: layout.headBottom }]}><NoticeCard key={notice.key} notice={notice} low={layout.land && !layout.pad} /></View>
      ) : null}
      {page ? null : groupLayers(hud)}
      <Appear when={view.opening || state?.diagnosing === true} style={StyleSheet.absoluteFill} duration={260}>
        <OpeningPage layout={layout} item={item} line={line} prepared={state?.prepared ?? false} onClose={player.leave} />
      </Appear>
      {last && item ? (
        <EndPage
          layout={layout} item={item} line={line} next={item.nextEpisode} countdown={card.countdownSeconds}
          onNext={() => onOverlay({ kind: "playNow" })} onStay={() => onOverlay({ kind: "cancelNextCountdown" })} onAgain={player.again} onDone={player.leave}
        />
      ) : null}
      {covering === "presence" ? <StillWatchingPage presence={presence} session={session} layout={layout} image={item?.posterUrl ?? null} /> : null}
      <TracksPanel visible={panel === "tracks"} onClose={closePanel} session={session} view={view} />
      <QualityPanel visible={panel === "quality"} onClose={closePanel} session={session} view={view} why={why} />
      {item?.seriesId ? <EpisodesPanel visible={panel === "episodes"} onClose={closePanel} item={item} onPick={player.go} /> : null}
    </>
  );

  function saidOf(): string {
    if (!cast.active) return t("airplayActive");
    if (cast.connecting) return t("cast.connecting", { device: cast.deviceName ?? "TV" });
    return cast.deviceName ? t("cast.playingOn", { device: cast.deviceName }) : t("cast.playingOnTv");
  }
}

const noop = () => undefined;

/** Ce qui se propose au-dessus de la barre ; elle retirée, il descend près du bord. */
function Above({ layout, raised, children }: { layout: PlayerLayout; raised: boolean; children: ReactNode }) {
  const down = layout.bottom + 16;
  // Couché, il n'y a que quelques points entre la barre et les boutons du milieu.
  const up = layout.footTop + (layout.land && !layout.pad ? 2 : 14);
  const lift = useSharedValue(raised ? up - down : 0);
  useEffect(() => { lift.value = springTo(raised ? up - down : 0, "settle", { precision: 0.3 }); }, [raised, up, down, lift]);
  const style = useAnimatedStyle(() => ({ transform: [{ translateY: -lift.value }] }));
  return <Animated.View pointerEvents="box-none" style={[st.above, { right: layout.right, bottom: down }, style]}>{children}</Animated.View>;
}

const st = StyleSheet.create({
  above: { position: "absolute", alignItems: "flex-end" },
  notice: { position: "absolute", left: 12, right: 12, alignItems: "center" },
});
