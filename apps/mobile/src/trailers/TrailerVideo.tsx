import { forwardRef, memo, useCallback, useEffect, useImperativeHandle, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Video, { type OnLoadData, type OnProgressData, type OnVideoErrorData, type VideoRef } from "react-native-video";
import type { SharedValue } from "react-native-reanimated";
import type { DiscoveryRelayHeader } from "@tentacle-tv/core/generated/DiscoveryRelayHeader";
import type { DiscoveryRelayStream } from "@tentacle-tv/core/generated/DiscoveryRelayStream";
import { SubtitleOverlay } from "@/components/player/SubtitleOverlay";

export interface TrailerVideoHandle {
  seek: (seconds: number) => void;
}

interface TrailerVideoProps {
  stream: DiscoveryRelayStream;
  headers: readonly DiscoveryRelayHeader[];
  paused: boolean;
  muted: boolean;
  subtitleUrl: string | null;
  /** De 0 à 1, écrit à chaque quart de seconde : la barre le suit sans rendu. */
  progress: SharedValue<number>;
  onLength: (seconds: number) => void;
  onStarted: () => void;
  /** La raison va au serveur, jamais à l'écran. */
  onFailed: (reason: string) => void;
  onEnded: () => void;
}

/** Pas d'image en 15 s : la lecture a échoué. AVPlayer peut attendre sans fin un flux qui ne répond pas. */
export const START_TIMEOUT_MS = 15_000;

/**
 * La vidéo d'une bande-annonce : le lecteur du système sur le flux que le moteur a donné. Chaque lecture FINIT — sa
 * première image, sa fin, ou un échec — et une seule fois. Les commandes sont à l'écran, pas au système.
 */
export const TrailerVideo = memo(forwardRef<TrailerVideoHandle, TrailerVideoProps>(function TrailerVideo(
  { stream, headers, paused, muted, subtitleUrl, progress, onLength, onStarted, onFailed, onEnded }, ref,
) {
  const video = useRef<VideoRef>(null);
  const [position, setPosition] = useState(0);
  const length = useRef(0);
  const latest = useRef({ onStarted, onFailed, onEnded });
  latest.current = { onStarted, onFailed, onEnded };
  const state = useRef({ started: false, done: false });
  useImperativeHandle(ref, () => ({
    seek: (seconds) => { video.current?.seek(seconds); setPosition(seconds); progress.value = length.current ? seconds / length.current : 0; },
  }), [progress]);

  const finish = useCallback((reason: string | null) => {
    if (state.current.done) return;
    state.current.done = true;
    if (reason === null) latest.current.onEnded(); else latest.current.onFailed(reason);
  }, []);
  useEffect(() => {
    state.current = { started: false, done: false };
    length.current = 0;
    progress.value = 0;
    setPosition(0);
    const timer = setTimeout(() => { if (!state.current.started) finish(`aucune image en ${START_TIMEOUT_MS / 1000} s`); }, START_TIMEOUT_MS);
    return () => clearTimeout(timer);
  }, [stream.url, finish, progress]);

  const start = useCallback(() => {
    if (state.current.started || state.current.done) return;
    state.current.started = true;
    latest.current.onStarted();
  }, []);
  const load = useCallback((data: OnLoadData) => { length.current = data.duration; onLength(data.duration); }, [onLength]);
  const advance = useCallback(({ currentTime }: OnProgressData) => {
    if (currentTime > 0.05) start();
    setPosition(currentTime);
    if (length.current > 0) progress.value = Math.min(1, currentTime / length.current);
  }, [start, progress]);
  const fail = useCallback(({ error }: OnVideoErrorData) => {
    const code = error?.code ?? error?.errorCode ?? "?";
    finish(`lecteur ${code} : ${error?.localizedDescription ?? error?.localizedFailureReason ?? error?.error ?? error?.errorString ?? "?"}`);
  }, [finish]);
  const source = useMemo(() => ({
    uri: stream.url,
    ...(stream.hls ? { type: "m3u8" as const } : {}),
    // Le relais reconnaît la session ; Dailymotion lu en direct n'a rien à recevoir de nous.
    ...(headers.length > 0 ? { headers: Object.fromEntries(headers.map(({ name, value }) => [name, value])) } : {}),
  }), [stream, headers]);

  return (
    <View style={StyleSheet.absoluteFill}>
      <Video
        ref={video} key={stream.url} source={source} style={StyleSheet.absoluteFill} resizeMode="contain" paused={paused} muted={muted}
        progressUpdateInterval={250} onLoad={load} onReadyForDisplay={start} onProgress={advance} onError={fail} onEnd={() => finish(null)}
      />
      <SubtitleOverlay vttUrl={subtitleUrl} currentTime={position} />
    </View>
  );
}));
