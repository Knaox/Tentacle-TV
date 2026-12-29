import { useEffect, useImperativeHandle, useMemo, useRef, useState } from "react";
import { Platform, StyleSheet, useWindowDimensions } from "react-native";
import { MpvPlayerView, type MpvPlayerViewHandle, type MpvSource, type MpvTrack } from "../../../modules/mpv-player";
import { positionAbove } from "../subtitles/floor";
import { useGlide } from "../subtitles/useGlide";
import { useEngineSettings } from "./engineSettings";
import { subtitleMove, tracksOf } from "./mpvTracks";
import type { SurfaceProps } from "./surface";

const ANDROID = Platform.OS === "android";
/** Au bout du flux, mpv se met en pause de lui-même, juste avant de se dire fini : cette pause-là n'est celle de personne. */
const PAUSE_OF_THE_END_MS = 250;

/** Une piste d'avance : mpv compte à partir de 1, le moteur l'écrit en texte. */
const trackId = (id: string | null | undefined): number | undefined => (id ? Number(id) : undefined);

interface Props extends SurfaceProps {
  /** Android : la fréquence que l'écran a prise pour ce film ; 0 : la sienne. */
  refreshRate: number;
}

/**
 * Le lecteur AVANCÉ (libmpv, iOS et Android). Il rend lui-même ses pistes et ses sous-titres, styles compris. Chaque
 * évènement porte le numéro de l'ouverture dont il parle : le raconteur écarte les échos.
 */
export function MpvSurface({ ref, load, teller, paused, rate, refreshRate, subtitleFloor, picture, onPausedByItself, onProgress, onPictureInPicture, onAirPlay, onPicture }: Props) {
  const view = useRef<MpvPlayerViewHandle>(null);
  const { subtitleScale, subtitlePosition } = useEngineSettings();
  const place = useGlide(positionAbove(subtitleFloor, subtitlePosition, useWindowDimensions(), picture));
  const number = load.load;
  const pausedAt = useRef(0);
  /** L'ouverture arrivée au bout, et la dernière dont le fichier est chargé. */
  const [over, setOver] = useState(0);
  const [loaded, setLoaded] = useState(0);
  /** Ce que mpv a listé, et l'image dont on a déjà parlé. */
  const known = useRef<{ load: number; tracks: readonly MpvTrack[]; width: number | null; shown: boolean }>({ load: 0, tracks: [], width: null, shown: false });

  const list = (event: { load: number; tracks: readonly MpvTrack[] }) => {
    if (known.current.load !== event.load) known.current = { load: event.load, tracks: [], width: null, shown: false };
    known.current.tracks = event.tracks;
    teller.listed(event.load, tracksOf(event.tracks, load.files, known.current.width));
  };

  useImperativeHandle(ref, () => ({
    seek: (seconds) => {
      teller.tell(number, { seeking: true });
      void view.current?.seekTo(seconds);
    },
    audio: (pick) => {
      const id = trackId(pick.id);
      if (id === undefined) return;
      void view.current?.setAudioTrack(id);
      teller.picked(number, { audioOn: pick.id });
    },
    subtitle: (subtitle) => {
      const move = subtitleMove(subtitle, known.current.tracks, load.files);
      if (move.kind === "off") void view.current?.setSubtitleTrack(-1);
      else if (move.kind === "show") void view.current?.setSubtitleTrack(move.id);
      else if (move.kind === "add") void view.current?.addSubtitle(move.url, true);
      teller.picked(number, { subtitleOn: subtitle });
    },
    tune: (reserveSeconds, seekBackoffSeconds) => void view.current?.tune(reserveSeconds, seekBackoffSeconds),
    checkStream: () => {
      const tell = ({ ended, untilSeconds }: { ended?: boolean; untilSeconds?: number }) =>
        teller.notice(number, { kind: "streamChecked", ended: ended ?? null, untilSeconds: untilSeconds ?? null });
      view.current?.checkStream().then(tell, () => tell({}));
    },
    // La vue est peut-être déjà partie : elle s'éteint alors d'elle-même.
    release: () => void view.current?.release().catch(() => undefined),
    enterPictureInPicture: () => { if (!ANDROID) void view.current?.startPictureInPicture(); },
  }), [number, load.files, teller]);

  // Une ouverture, une source : la même ne se recharge pas.
  const source = useMemo<MpvSource>(() => {
    const file = load.subtitle.kind === "file" ? load.subtitle.key : null;
    const beside = load.files.find((known) => known.key === file);
    return {
      load: number,
      url: load.url,
      startPosition: load.startSeconds > 0 ? load.startSeconds : undefined,
      audioId: trackId(load.audio?.id),
      subtitleId: load.subtitle.kind === "track" ? trackId(load.subtitle.id) : undefined,
      externalSubtitles: beside ? [{ url: beside.url, select: true }] : undefined,
      reserveSeconds: load.reserveSeconds ?? undefined,
      seekBackoffSeconds: load.seekBackoffSeconds,
    };
  }, [number]); // eslint-disable-line react-hooks/exhaustive-deps

  // Après une fin, « joue » attend le fichier suivant : dit trop tôt, mpv, encore au bout de l'ancien, se remettait en pause.
  const still = paused || (over !== 0 && over !== number && loaded !== number);
  // Android, petite fenêtre : l'activité est « en pause », React Native garde les props pour le retour, où elles se rejouaient toutes.
  // La pause y est donc un ordre ; la prop ne dit que celle du départ.
  const atFirst = useRef(still).current;
  useEffect(() => { if (ANDROID) void view.current?.setPaused(still); }, [still]);

  // Le même objet tant que c'est le même film : le glissement des sous-titres ne réécrit pas l'écran verrouillé.
  const { title, subtitleLine, posterUrl } = load;
  const nowPlaying = useMemo(() => ({ title, artist: subtitleLine ?? "", artworkUrl: posterUrl ?? undefined }), [title, subtitleLine, posterUrl]);

  return (
    <MpvPlayerView
      ref={view}
      style={StyleSheet.absoluteFill}
      source={source}
      paused={ANDROID ? atFirst : still}
      speed={rate}
      nowPlaying={nowPlaying}
      subtitleScale={subtitleScale}
      subtitlePosition={place}
      frameRate={ANDROID ? refreshRate : undefined}
      onLoad={({ nativeEvent: info }) => {
        known.current = { load: info.load, tracks: [], width: info.width || null, shown: false };
        setLoaded(info.load);
        if (info.width && info.height) onPicture(info.width, info.height);
        teller.tell(info.load, { phase: "ready", durationSeconds: info.duration > 0 ? info.duration : null });
        list(info);
      }}
      onTracksChanged={({ nativeEvent }) => list(nativeEvent)}
      onVideoParams={({ nativeEvent: { width, height } }) => { if (width && height) onPicture(width, height); }}
      onRestart={({ nativeEvent: { load: opened, position } }) => {
        const first = known.current.load === opened && !known.current.shown;
        known.current.shown = true;
        onProgress(position, 0);
        teller.tell(opened, { phase: "ready", started: true, seeking: false, positionSeconds: position },
          first ? { kind: "firstFrame" } : { kind: "seekLanded", seconds: position });
      }}
      onProgress={({ nativeEvent: { load: opened, position, duration, cacheSeconds, inputBps } }) => {
        // Avant l'image, mpv dit 0 : ce n'est pas une position.
        const placed = known.current.shown;
        if (placed) onProgress(position, position + cacheSeconds);
        teller.tell(opened, { inputBps, durationSeconds: duration > 0 ? duration : null, ...(placed ? { positionSeconds: position } : null) });
      }}
      onBuffering={({ nativeEvent }) => teller.tell(nativeEvent.load, { buffering: nativeEvent.buffering })}
      onEnd={({ nativeEvent }) => {
        // Gardée, elle rouvrait EN PAUSE un film que le retour du serveur devait relancer.
        const itsOwn = Date.now() - pausedAt.current < PAUSE_OF_THE_END_MS;
        setOver(nativeEvent.load);
        teller.tell(nativeEvent.load, { phase: "ended", ...(itsOwn ? { paused: false } : null) }, { kind: "ended" });
      }}
      onError={({ nativeEvent: { load: opened, code, message } }) => {
        // Sans numéro : le lecteur lui-même n'a pas pu naître, l'ouverture en cours est la sienne.
        const fault = code === 0 ? { kind: "engineFailed" as const } : { kind: "mpv" as const, code: code ?? null, message: code ? null : message };
        teller.failed(opened || number, fault);
      }}
      onPlaybackStateChange={({ nativeEvent }) => {
        if (nativeEvent.paused === paused) return;
        if (nativeEvent.paused) pausedAt.current = Date.now();
        onPausedByItself(nativeEvent.paused);
      }}
      onAirPlayRoute={({ nativeEvent }) => onAirPlay(nativeEvent.active)}
      onPipChanged={({ nativeEvent }) => onPictureInPicture(nativeEvent.active)}
    />
  );
}
