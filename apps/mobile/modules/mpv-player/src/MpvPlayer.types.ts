// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/src/MpvPlayer.types.ts, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : contrat
// d'événements du lecteur avancé, identité des pistes par ff-index.
import type { StyleProp, ViewStyle } from "react-native";

export type MpvTrackType = "video" | "audio" | "sub";

/**
 * Une piste telle que mpv la voit. `id` est l'identifiant mpv (1 par type),
 * `ffIndex` l'index ffprobe — celui que Jellyfin appelle `MediaStream.Index` —
 * pour une piste du fichier ; un sous-titre ajouté par `sub-add` se reconnaît à
 * `externalFilename` (l'URL exacte passée à l'ajout).
 */
export interface MpvTrack {
  id: number;
  type: MpvTrackType;
  ffIndex?: number;
  external: boolean;
  externalFilename?: string;
  title?: string;
  lang?: string;
  codec?: string;
  channels?: number;
  width?: number;
  height?: number;
  selected: boolean;
  default: boolean;
  forced: boolean;
}

export type MpvHdrMode = "sdr" | "hdr10" | "hlg" | "unknown";

/** Tout évènement du fichier dit de quelle ouverture il parle (`MpvSource.load`). */
export interface MpvNumbered {
  load: number;
}

export interface MpvLoadEvent extends MpvNumbered {
  duration: number;
  width?: number;
  height?: number;
  fps?: number;
  hdr: MpvHdrMode;
  hwdec?: string;
  tracks: MpvTrack[];
}

/** Après la première image décodée : dimensions réelles et plage dynamique. */
export interface MpvVideoParamsEvent extends MpvNumbered {
  width: number;
  height: number;
  hdr: MpvHdrMode;
  hwdec?: string;
}

export interface MpvProgressEvent extends MpvNumbered {
  position: number;
  duration: number;
  cacheSeconds: number;
  /** Ce que le flux reçoit, en bits par seconde ; 0 : sa réserve est pleine. */
  inputBps: number;
}

/** L'image est là : la première d'un fichier, ou celle d'un saut. */
export interface MpvRestartEvent extends MpvNumbered {
  position: number;
}

export interface MpvBufferingEvent extends MpvNumbered {
  buffering: boolean;
}

export interface MpvErrorEvent extends MpvNumbered {
  message: string;
  /** `mpv_error`, quand mpv le dit (iOS) ; 0 ou absent : l'échec ne vient pas de lui, ou ne dit pas pourquoi. */
  code?: number;
}

export interface MpvPlaybackStateEvent {
  paused: boolean;
}

export interface MpvPipEvent {
  active: boolean;
}

export interface MpvAirPlayRouteEvent {
  active: boolean;
}

export interface MpvTracksEvent extends MpvNumbered {
  tracks: MpvTrack[];
}

export interface MpvExternalSubtitle {
  url: string;
  /** Sélectionner cette piste dès son ajout. */
  select?: boolean;
}

/** La réserve a-t-elle atteint la fin du flux, et jusqu'où va-t-elle ? Un champ absent : mpv ne le dit pas. */
export interface MpvStreamCheck {
  ended?: boolean;
  untilSeconds?: number;
}

/**
 * La source à charger. Une séance du moteur numérote ses ouvertures (`load`) et désigne les pistes par leur
 * identifiant mpv ; l'écran local d'avant les désigne par `ffIndex` (index Jellyfin) et force un rechargement de la même
 * URL par `reloadToken`. Les sous-titres à part portent leur propre `select`.
 */
export interface MpvSource {
  /** Le numéro de l'ouverture, redit par chaque évènement. */
  load?: number;
  /** Une adresse, ou le chemin d'un titre gardé. */
  url: string;
  headers?: Record<string, string>;
  startPosition?: number;
  externalSubtitles?: MpvExternalSubtitle[];
  initialAudioFfIndex?: number;
  initialSubtitleFfIndex?: number;
  reloadToken?: string;
  audioId?: number;
  subtitleId?: number;
  /** Les secondes de film à charger avant de partir. */
  reserveSeconds?: number;
  /** Le recul du démultiplexeur d'un saut exact, en secondes. */
  seekBackoffSeconds?: number;
}

export interface MpvNowPlaying {
  title?: string;
  artist?: string;
  artworkUrl?: string;
  artworkHeaders?: Record<string, string>;
}

export interface MpvTechnicalInfo {
  videoWidth?: number;
  videoHeight?: number;
  videoCodec?: string;
  audioCodec?: string;
  fps?: number;
  videoBitrate?: number;
  audioBitrate?: number;
  cacheSeconds?: number;
  droppedFrames?: number;
  /** Décodeur réellement à l'œuvre (`hwdec-current`) : "videotoolbox" ou "no". */
  hwdec?: string;
  audioOutput?: string;
  audioChannels?: string;
  hdr?: MpvHdrMode;
  /** Les dernières lignes du journal natif, pour le panneau « Détails ». */
  log?: string[];
}

type NativeEvent<T> = (event: { nativeEvent: T }) => void;

/** Les props de la vue native (celles que `MpvPlayerModule.swift` déclare). */
export interface MpvPlayerNativeProps {
  source?: MpvSource;
  paused?: boolean;
  speed?: number;
  nowPlaying?: MpvNowPlaying;
  /** Facteur d'échelle des sous-titres (1 = taille de la piste). */
  subtitleScale?: number;
  /** Position verticale en pourcentage de la hauteur (100 = bas de l'image). */
  subtitlePosition?: number;
  /** Décalage des sous-titres en secondes (positif = plus tard). */
  subtitleDelay?: number;
  /** Décalage audio en secondes (positif = son retardé). */
  audioDelay?: number;
  pipAutoStart?: boolean;
  /**
   * Android seulement : la cadence du film, sur laquelle l'écran se cale
   * (0 = ne rien demander ; la fréquence d'origine revient). iOS l'ignore.
   */
  frameRate?: number;
  style?: StyleProp<ViewStyle>;
  onLoad?: NativeEvent<MpvLoadEvent>;
  onProgress?: NativeEvent<MpvProgressEvent>;
  onBuffering?: NativeEvent<MpvBufferingEvent>;
  onRestart?: NativeEvent<MpvRestartEvent>;
  onEnd?: NativeEvent<MpvNumbered>;
  onError?: NativeEvent<MpvErrorEvent>;
  onTracksChanged?: NativeEvent<MpvTracksEvent>;
  onVideoParams?: NativeEvent<MpvVideoParamsEvent>;
  onPipChanged?: NativeEvent<MpvPipEvent>;
  onPlaybackStateChange?: NativeEvent<MpvPlaybackStateEvent>;
  onAirPlayRoute?: NativeEvent<MpvAirPlayRouteEvent>;
}

/** Les commandes impératives de la vue, exposées par la ref. */
export interface MpvPlayerViewHandle {
  /** Android : la pause en ordre direct, que la petite fenêtre laisse passer (une prop, non). */
  setPaused(paused: boolean): Promise<void>;
  seekTo(seconds: number): Promise<void>;
  getPosition(): Promise<number>;
  /** Identifiant mpv (négatif = aucune piste). */
  setAudioTrack(id: number): Promise<void>;
  setSubtitleTrack(id: number): Promise<void>;
  addSubtitle(url: string, select: boolean): Promise<void>;
  /** La réserve de départ et le recul des sauts exacts ; `null` ne change rien. */
  tune(reserveSeconds: number | null, seekBackoffSeconds: number | null): Promise<void>;
  checkStream(): Promise<MpvStreamCheck>;
  getTracks(): Promise<MpvTrack[]>;
  getTechnicalInfo(): Promise<MpvTechnicalInfo>;
  startPictureInPicture(): Promise<void>;
  stopPictureInPicture(): Promise<void>;
  isPictureInPictureSupported(): Promise<boolean>;
  isPictureInPictureActive(): Promise<boolean>;
  /** Détruit l'instance mpv (décodeur, cache) ; la vue reste utilisable. */
  stop(): Promise<void>;
  /**
   * Quitter le lecteur : mpv, image dans l'image, écran verrouillé et session
   * audio s'éteignent pour de bon — à appeler AVANT de fermer l'écran, pendant
   * que la vue existe encore. La vue ne se relance plus.
   */
  release(): Promise<void>;
}
