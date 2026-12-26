import { useState, useRef, useCallback, useEffect, useMemo } from "react";
import { useRouter } from "expo-router";
import type { ProblemActionKey } from "@tentacle-tv/shared";
import type { PlayerEngineHandle } from "../player/engine/types";
import { useLocalPlayerPlayback } from "../hooks/offline/useLocalPlayerPlayback";
import { useLocalSnapshotItem, useLocalSnapshotJson } from "../hooks/offline/useLocalSnapshot";
import type { MediaItem } from "@tentacle-tv/shared";
import { localRouterItem } from "../hooks/offline/localRouterItem";
import { usePlayerEngine } from "../player/engine/usePlayerEngine";
import { useAirPlayRestoreSeek } from "../player/engine/useAirPlayRoute";
import { useEngineSettings } from "../player/engine/engineSettings";
import { usePlayerDevHook } from "../player/engine/usePlayerDevHook";
import { usePlayerHandlers } from "../hooks/usePlayerHandlers";
import { usePlaybackOverlayMobile } from "../hooks/usePlaybackOverlayMobile";
import { MobilePlayerOverlay } from "../components/MobilePlayerOverlay";
import { useMobileStillWatching } from "../player/stillWatching/useMobileStillWatching";
import { LocalPlaybackBadge } from "../components/player/LocalPlaybackBadge";
import { PlayerVideoSurface } from "../components/player/PlayerVideoSurface";
import { PlaybackProblemView } from "../components/problems/PlaybackProblemView";
import { localExists, type OfflineLocalSource } from "../offline/engineApi";
import { usePlaybackFailure, usePlaybackProblemModel } from "../player/problems/usePlaybackFailure";
import { PlayerStatusBar, useChromeVisibility } from "../player/chrome/PlayerStatusBar";
import { usePlayerScreenPip } from "../player/pip/usePlayerScreenPip";
import { PlayerTopActions } from "../components/player/PlayerTopActions";

interface Props {
  itemId: string;
  localSource: OfflineLocalSource;
  /** Un instant demandé (« Depuis le début » : 0) ; absent, la reprise de l'appareil. */
  startSeconds?: number;
}

/**
 * Le lecteur d'un titre PRÉSENT sur l'appareil — même en ligne, sans une
 * seule requête : le fichier `file://`, la reprise locale, la progression en
 * SQLite et un seul envoi à la sortie. Même squelette que `PlayerScreen`,
 * sans PlaybackInfo, préférences serveur, arrière-plan Android ni qualité.
 * Le moteur est décidé par la même façade, sur le snapshot du fichier : le
 * lecteur avancé lit le MKV et ses pistes tel quel, le lecteur système garde
 * ce qu'il lit le mieux.
 */
export function LocalPlayerScreen({ itemId, localSource, startSeconds }: Props) {
  const router = useRouter();
  const engineRef = useRef<PlayerEngineHandle>(null);

  const snapshotItem = useLocalSnapshotItem(itemId, localSource);
  // Le moteur ne se décide qu'une fois item.json lu (même requête, même cache) :
  // décidé sur l'item minimal, le lecteur avancé démarrait puis cédait la place.
  const { isFetched: snapshotReady } = useLocalSnapshotJson<MediaItem>(itemId, "item.json");
  // Le routeur juge le FICHIER gardé : une variante recompressée est un MP4, pas la source.
  const routerItem = useMemo(() => localRouterItem(snapshotItem, localSource), [snapshotItem, localSource]);
  const eng = usePlayerEngine(routerItem);
  const engineSettings = useEngineSettings();
  const pb = useLocalPlayerPlayback(itemId, localSource, eng.engine);
  const [paused, setPaused] = useState(false);
  const [currentTime, setCurrentTime] = useState(0);
  const [bufferedTime, setBufferedTime] = useState(0);
  const [isBuffering, setIsBuffering] = useState(true);
  const [overlayVisible, setOverlayVisible] = useState(true);
  const [videoReady, setVideoReady] = useState(false);
  const resumeApplied = useRef(false);
  const retryCount = useRef(0);
  const retryingRef = useRef(false);
  const hasEverPlayed = useRef(false);
  // L'échec d'un fichier de l'appareil : absent, abîmé, ou que l'appareil ne décode pas.
  const failure = usePlaybackFailure({
    streamUrl: localSource.fileUri, headers: {}, started: videoReady, transcoding: false, burningSubtitles: false, local: true,
  });
  const failed = failure.diagnosed !== null || failure.diagnosing;
  const [isAirPlaying, setIsAirPlaying] = useState(false);
  const [ended, setEnded] = useState(false);
  const [scrubbing, setScrubbing] = useState(false);
  // La barre d'état du système suit les commandes (`PlayerStatusBar`).
  const chrome = useChromeVisibility(overlayVisible);


  // Nouveau titre : remise à zéro des gardes ; la position de départ vient de la source locale.
  useEffect(() => {
    resumeApplied.current = false;
    retryCount.current = 0;
    setIsBuffering(true);
    setPaused(false);
    setBufferedTime(0);
    setEnded(false);
  }, [itemId]);

  useEffect(() => {
    setVideoReady(false);
    retryingRef.current = false;
  }, [pb.fetchNonce]);

  // Le fichier a disparu (relance, ou dès l'ouverture) : le dire.
  const { report } = failure;
  useEffect(() => {
    if (pb.mediaMissing) report({ from: "missingFile" });
  }, [pb.mediaMissing, report]);

  // Rien après 20 s : une relance (le fichier a-t-il disparu ?), puis le message.
  useEffect(() => {
    if (videoReady || failed) return;
    const timer = setTimeout(() => {
      if (!videoReady && !retryingRef.current) {
        if (retryCount.current < 1) {
          retryCount.current++;
          retryingRef.current = true;
          pb.retry();
        } else {
          report({ from: "marker", marker: "startTimeout" });
        }
      }
    }, 20_000);
    return () => clearTimeout(timer);
  }, [pb.fetchNonce, videoReady, failed]); // eslint-disable-line react-hooks/exhaustive-deps

  // Un moteur a calé sur le fichier : l'autre, s'il est plausible — même
  // fichier, même position ; personne ne transcode un titre déjà sur l'appareil.
  const onDirectPlayFailed = useCallback((): boolean => {
    const next = eng.fallbackEngine();
    if (next === null) return false;
    eng.forceEngine(next, "fallback");
    return true;
  }, [eng]);

  const {
    handleLoad, handleProgress, handleEnd, handleError, handleSeek,
    leavePlayer, handleNextEpisode, handlePrevEpisode,
  } = usePlayerHandlers({
    itemId, pb, engineRef, paused,
    resumeApplied, retryCount, retryingRef, hasEverPlayed,
    setCurrentTime, setBufferedTime, setIsBuffering, setVideoReady,
    // Les deux moteurs ont calé : absent si le fichier a disparu, sinon le diagnostic.
    onFailure: (error) => report(localExists(localSource.fileUri) ? { from: "engine", engine: eng.engine, error } : { from: "missingFile" }),
    onDirectPlayFailed,
    onEnded: () => { setEnded(true); },
    startOverrideSeconds: startSeconds,
  });

  const playback = usePlaybackOverlayMobile({
    itemId, pb, currentTime, ended, hasStarted: videoReady,
    controlsVisible: overlayVisible,
    scrubbing,
    onSeek: handleSeek,
    onNextEpisode: handleNextEpisode,
    onEndOfPlayback: leavePlayer,
  });

  // AirPlay sur un fichier local lu par le lecteur système : pas de bascule de
  // moteur (le lecteur avancé ne diffuse pas, le système ne lit pas un MKV),
  // seulement la position rétablie quand l'AVPlayer recharge son flux.
  const restoreAfterAirPlay = useAirPlayRestoreSeek({ engineRef, positionRef: pb.positionRef, streamOffset: 0, videoReady });
  const onExternalPlaybackChange = useCallback((active: boolean) => {
    setIsAirPlaying(active);
    restoreAfterAirPlay(active);
  }, [restoreAfterAirPlay]);

  // Développement : le lecteur local pilotable depuis l'inspecteur (pas d'AirPlay à simuler ici).
  usePlayerDevHook(useMemo(() => ({
    engine: eng.engine, audioIndex: pb.audioIndex, subtitleIndex: pb.subtitleIndex, isDirectPlay: true,
    changeAudio: pb.changeAudio, changeSubtitle: pb.changeSubtitle, seek: handleSeek, setPaused,
    simulateAirPlay: () => undefined,
    changeQuality: () => undefined,
    technicalInfo: () => engineRef.current?.getTechnicalInfo?.() ?? Promise.resolve({}),
    leave: leavePlayer,
  }), [eng.engine, pb.audioIndex, pb.subtitleIndex, pb.changeAudio, pb.changeSubtitle, handleSeek, leavePlayer]));

  const toggleOverlay = useCallback(() => setOverlayVisible((v) => !v), []);
  // Image dans l'image : même règle que le lecteur serveur (`pipPolicy.ts`).
  const pip = usePlayerScreenPip({ engineRef, paused, started: videoReady, ended, failed, remote: isAirPlaying,
    streams: pb.streams, setPaused, seekBy: (delta) => handleSeek(pb.positionRef.current + delta), onClosed: leavePlayer,
    hideOverlay: () => setOverlayVisible(false) });
  // « Vous regardez encore ? » — hors ligne aussi : le réglage a sa copie sur l'appareil.
  const stillWatching = useMobileStillWatching({ paused, buffering: isBuffering, started: videoReady, setPaused });

  // Le message : réessayer sur l'appareil, ou regarder en ligne (le serveur
  // convertit ce que l'appareil ne lit pas) — la route est contournée.
  const problem = usePlaybackProblemModel(failure.diagnosed, { canPlayOnline: pb.online });
  const onProblemAction = (key: ProblemActionKey) => {
    if (key === "retry") {
      failure.clear();
      retryCount.current = 0;
      retryingRef.current = false;
      pb.retry();
    } else if (key === "playOnline") router.replace(`/watch/${itemId}?source=server`);
    else leavePlayer();
  };
  if (problem) {
    return <><PlayerStatusBar controlsVisible={false} pipActive={false} /><PlaybackProblemView model={problem} item={pb.item} onAction={onProblemAction} onBack={leavePlayer} /></>;
  }

  if (!snapshotReady) return null;

  return (
    <PlayerVideoSurface
      engine={eng.engine}
      engineRef={engineRef}
      streamUrl={pb.streamUrl as string}
      headers={pb.headers}
      startPositionMs={startSeconds === undefined ? pb.startPositionMs : startSeconds * 1000}
      isDirectPlay
      streams={pb.streams}
      // Les index sont ceux du moteur qui lit : Jellyfin pour le lecteur
      // avancé, positions du fichier pour le lecteur système.
      selectedAudioIndex={eng.engine === "mpv" ? pb.audioIndex : -1}
      selectedSubtitleIndex={eng.engine === "mpv" ? pb.subtitleIndex : -1}
      externalSubtitles={pb.externalSubtitles}
      textTracks={[]}
      title={pb.item?.Name ?? ""}
      artist={pb.item?.SeriesName ?? ""}
      paused={paused}
      audioTrackSelectedIndex={eng.engine === "native" ? pb.audioIndex : -1}
      videoReady={videoReady}
      currentTime={currentTime}
      subtitleVttUrl={pb.subtitleVttUrl}
      subtitleScale={engineSettings.subtitleScale}
      subtitlePosition={engineSettings.subtitlePosition}
      isAirPlaying={isAirPlaying}
      showLoading={isBuffering && !hasEverPlayed.current}
      overlayVisible={overlayVisible}
      reloadToken={String(pb.fetchNonce)}
      onLoad={(data) => { pb.onLoad(data); handleLoad(data); }}
      onProgress={handleProgress}
      onEnd={handleEnd}
      onError={handleError}
      onBuffering={setIsBuffering}
      onExternalPlaybackChange={onExternalPlaybackChange}
      onPausedChange={stillWatching.onPausedChange}
      onSeek={handleSeek}
      onToggleOverlay={toggleOverlay} onActivity={stillWatching.reportActivity}
      onSwipeDown={leavePlayer}
      onPipChange={pip.onEngineChange}
    >
      <PlayerStatusBar controlsVisible={chrome.shown && videoReady} pipActive={pip.active} />
      {!pip.active && <>
      <MobilePlayerOverlay
        title={pb.item?.Name ?? ""}
        currentTime={currentTime}
        duration={pb.jellyfinDuration || 0}
        bufferedTime={bufferedTime}
        paused={paused}
        audioTracks={pb.audioTracks}
        subtitleTracks={pb.subtitleTracks}
        selectedAudio={pb.audioIndex}
        selectedSubtitle={pb.subtitleIndex}
        // Un fichier local n'a ni palier ni plafond : la section Qualité est absente.
        qualityKey="original"
        qualityPresets={[]}
        playback={playback} stillWatching={stillWatching}
        nextEpisode={pb.episodeNav.nextEpisode}
        previousEpisode={pb.episodeNav.previousEpisode}
        item={pb.item}
        mediaSourceId={pb.mediaSourceId}
        localTrickplay={pb.localTrickplay}
        nextArtwork={pb.nextArtwork}
        localSession
        onPlayPause={() => setPaused((p) => !p)}
        onSeek={handleSeek}
        onBack={leavePlayer}
        onSelectAudio={pb.changeAudio}
        onSelectSubtitle={pb.changeSubtitle}
        onSelectQuality={() => undefined}
        onNextEpisode={handleNextEpisode}
        onPreviousEpisode={handlePrevEpisode}
        onScrubStateChange={setScrubbing}
        visible={overlayVisible}
        onToggle={toggleOverlay}
        onFadeStart={chrome.onFadeStart}
        topActions={<PlayerTopActions pip={pip} />}
      />
      <LocalPlaybackBadge visible={overlayVisible} />
      </>}
    </PlayerVideoSurface>
  );
}
