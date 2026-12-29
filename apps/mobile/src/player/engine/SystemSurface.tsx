import { useCallback, useEffect, useImperativeHandle, useMemo, useRef, useState } from "react";
import { AppState, Platform, StyleSheet, View } from "react-native";
import Video, { SelectedTrackType, type OnLoadData, type VideoRef } from "react-native-video";
import type { PlayerAudioPick } from "@tentacle-tv/core/generated/PlayerAudioPick";
import type { PlayerSubtitle } from "@tentacle-tv/core/generated/PlayerSubtitle";
import { isAirPlayRouteActive, onSystemSound } from "../../../modules/mpv-player";
import { Subtitles } from "../subtitles/Subtitles";
import type { SurfaceProps } from "./surface";

const IOS = Platform.OS === "ios";
/** AVPlayer recharge son flux du début quand AirPlay s'allume : le temps de le laisser faire avant de l'y ramener. */
const AIRPLAY_SETTLE_MS = 500;

/** Un titre gardé arrive en chemin nu ; ce lecteur veut une adresse. */
const addressOf = (url: string) => (url.startsWith("/") ? `file://${encodeURI(url)}` : url);

/**
 * Le lecteur du SYSTÈME (AVPlayer, ExoPlayer, par react-native-video). Il joue l'ouverture que le moteur donne et raconte ce
 * qu'il fait. Ses sous-titres, il ne les rend pas : ceux du moteur arrivent en texte, l'app les dessine (`Subtitles`). Des
 * pistes de texte données à AVPlayer lui interdiraient AirPlay.
 */
export function SystemSurface({ ref, load, teller, clock, paused, rate, subtitleFloor, onPausedByItself, onSound, onProgress, onPictureInPicture, onAirPlay, onPicture }: SurfaceProps) {
  const video = useRef<VideoRef>(null);
  const [audio, setAudio] = useState<PlayerAudioPick | null>(load.audio);
  const [subtitle, setSubtitle] = useState<PlayerSubtitle>(load.subtitle);
  const [ready, setReady] = useState(0);
  const shown = useRef(false);
  /** Où l'on en est, et ce que le lecteur disait d'AirPlay : de quoi l'y ramener. */
  const live = useRef({ position: load.startSeconds, aimed: load.startSeconds, casting: false, paused });
  live.current.paused = paused;
  const number = load.load;

  // Une autre ouverture : les pistes sont celles qu'elle demande.
  const [opened, setOpened] = useState(number);
  if (opened !== number) {
    setOpened(number);
    setAudio(load.audio);
    setSubtitle(load.subtitle);
  }
  useEffect(() => {
    shown.current = false;
    live.current.position = load.startSeconds;
  }, [number]); // eslint-disable-line react-hooks/exhaustive-deps

  useImperativeHandle(ref, () => ({
    seek: (seconds) => {
      live.current.aimed = seconds;
      teller.tell(number, { seeking: true });
      video.current?.seek(seconds);
    },
    audio: (pick) => {
      setAudio(pick);
      teller.picked(number, { audioOn: pick.id });
    },
    subtitle: (next) => {
      setSubtitle(next);
      teller.picked(number, { subtitleOn: next });
    },
    // Ce lecteur dit lui-même un flux perdu : rien de plus à savoir.
    checkStream: () => teller.notice(number, { kind: "streamChecked", ended: null, untilSeconds: null }),
    release: () => video.current?.pause(),
    enterPictureInPicture: () => video.current?.enterPictureInPicture(),
  }), [number, teller]);

  // ⚠️ Mémoïsée sur l'ouverture : react-native-video recrée son lecteur dès que l'objet change.
  const source = useMemo(() => ({
    uri: addressOf(load.url),
    startPosition: load.startSeconds > 0 ? Math.round(load.startSeconds * 1000) : undefined,
    // Les adresses de Jellyfin n'ont pas toujours d'extension : ExoPlayer ne devine pas une liste HLS.
    ...(!IOS && load.kind === "hls" ? { type: "m3u8" } : {}),
    // L'écran verrouillé et le Centre de contrôle.
    metadata: { title: load.title, artist: load.subtitleLine ?? "", imageUri: load.posterUrl ?? undefined },
  }), [number]); // eslint-disable-line react-hooks/exhaustive-deps

  const loaded = useCallback((data: OnLoadData) => {
    const { width, height } = data.naturalSize ?? {};
    if (width && height) onPicture(width, height);
    setReady(number);
    teller.tell(number, { phase: "ready", durationSeconds: data.duration > 0 ? data.duration : null });
    teller.listed(number, {
      audio: (data.audioTracks ?? []).map((track) => ({
        id: String(track.index), language: track.language ?? null, title: track.title ?? null, codec: null, forced: false, default: false, file: null,
      })),
      subtitles: [],
      audioOn: load.audio?.id ?? null,
      subtitleOn: load.subtitle,
      width: width ?? null,
    });
  }, [number, load.audio, load.subtitle, teller, onPicture]);

  // Android, petite fenêtre : l'activité est « en pause » et React Native n'y applique plus aucune prop. Un ordre, lui, passe.
  useEffect(() => {
    if (IOS) return;
    if (paused) video.current?.pause();
    else video.current?.resume();
  }, [paused]);

  useEffect(() => onSystemSound(onSound), [onSound]);
  /** Android : ExoPlayer dit perdre et retrouver le son, sans dire pourquoi. Notre app devant, seul le système a pu le prendre. */
  const focusChanged = useCallback(({ hasAudioFocus }: { hasAudioFocus: boolean }) => {
    const inFront = AppState.currentState === "active";
    onSound(hasAudioFocus ? { fact: "back", mayResume: true } : { fact: "cut", forGood: false, late: false, place: { inFront, locked: false, sharedScreen: false } });
  }, [onSound]);

  /** La première image, dite une fois par ouverture. */
  const seen = useCallback(() => {
    if (shown.current) return;
    shown.current = true;
    teller.tell(number, { started: true, buffering: false }, { kind: "firstFrame" });
  }, [number, teller]);

  /**
   * iOS : l'écran verrouillé et le casque commandent AVPlayer sans passer par nous. Un saut, une attente et la fin l'arrêtent
   * aussi : seul un arrêt franc est un geste. (Sur Android, il s'arrête parce que l'app passe derrière : rien à retenir.)
   */
  const heardState = useCallback(({ isPlaying, isSeeking }: { isPlaying: boolean; isSeeking: boolean }) => {
    const facts = teller.current();
    if (isSeeking || !shown.current || facts.buffering || facts.seeking || facts.phase !== "ready") return;
    const atTheEnd = !isPlaying && facts.durationSeconds !== null && facts.durationSeconds - live.current.position < 1;
    if (isPlaying === live.current.paused && !atTheEnd) onPausedByItself(!isPlaying);
  }, [teller, onPausedByItself]);

  const airPlayChanged = useCallback((active: boolean) => {
    const rises = active && !live.current.casting;
    live.current.casting = active;
    // AVPlayer annonce faux puis vrai à chaque flux neuf : la route du son, elle, ne ment pas.
    onAirPlay(active || isAirPlayRouteActive());
    const { position } = live.current;
    if (rises && shown.current && position > 1) setTimeout(() => video.current?.seek(position), AIRPLAY_SETTLE_MS);
  }, [onAirPlay]);

  const track = load.kind !== "hls" && audio?.position != null ? { type: SelectedTrackType.INDEX, value: audio.position } : undefined;
  return (
    <View style={StyleSheet.absoluteFill}>
      <Video
        ref={video}
        source={source}
        style={StyleSheet.absoluteFill}
        resizeMode="contain"
        paused={paused}
        rate={rate}
        {...(IOS ? { playInBackground: true, playWhenInactive: true, enterPictureInPictureOnLeave: true } : { bufferConfig: BUFFER })}
        selectedAudioTrack={track}
        selectedTextTrack={ready === number ? { type: SelectedTrackType.DISABLED } : undefined}
        progressUpdateInterval={250}
        preventsDisplaySleepDuringVideoPlayback
        showNotificationControls={IOS}
        allowsExternalPlayback={IOS}
        onLoad={loaded}
        onReadyForDisplay={seen}
        onProgress={({ currentTime, playableDuration }) => {
          live.current.position = currentTime;
          // Pas d'image à attendre quand elle est ailleurs (AirPlay) : le film qui avance suffit.
          if (live.current.casting || currentTime > load.startSeconds + 0.25) seen();
          onProgress(currentTime, playableDuration);
          teller.tell(number, { phase: "ready", positionSeconds: currentTime });
        }}
        onBuffer={({ isBuffering }) => teller.tell(number, { buffering: isBuffering })}
        onSeek={({ currentTime }) => {
          live.current.position = currentTime;
          onProgress(currentTime, 0);
          teller.tell(number, { seeking: false, positionSeconds: currentTime }, { kind: "seekLanded", seconds: currentTime });
        }}
        onPlaybackStateChanged={IOS ? heardState : undefined}
        // Casque débranché : AVPlayer s'arrête de lui-même, ExoPlayer le dit seulement.
        onAudioBecomingNoisy={IOS ? undefined : () => onSound({ fact: "outputLost" })}
        onAudioFocusChanged={IOS ? undefined : focusChanged}
        onEnd={() => teller.tell(number, { phase: "ended" }, { kind: "ended" })}
        onError={(error) => {
          // Tombé pendant un saut, le lecteur d'Android en est resté à l'endroit quitté (celui d'Apple dit où il allait) : le film se
          // rouvrait là, une fois le serveur revenu.
          if (teller.current().seeking) teller.tell(number, { positionSeconds: live.current.aimed });
          teller.failed(number, { kind: "system", error });
        }}
        onExternalPlaybackChange={({ isExternalPlaybackActive }) => airPlayChanged(isExternalPlaybackActive)}
        onPictureInPictureStatusChanged={({ isActive }) => onPictureInPicture(isActive)}
      />
      <Subtitles subtitle={subtitle} files={load.files} clock={clock} floor={subtitleFloor} />
    </View>
  );
}

/** ExoPlayer : une réserve plus large que la sienne, pour une lecture sans à-coup. */
const BUFFER = { minBufferMs: 15_000, maxBufferMs: 50_000, bufferForPlaybackMs: 2_500, bufferForPlaybackAfterRebufferMs: 5_000 };
