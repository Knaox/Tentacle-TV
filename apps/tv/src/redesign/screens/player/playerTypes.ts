import type { SubtitleCue } from "@tentacle-tv/shared";
import type { Skin } from "../../skin/skin";

/**
 * Le contrat de l'habillage du lecteur : ce que `PlayerChromeView` reçoit,
 * tout résolu. Aucune donnée n'y est lue, aucun moteur n'y est chargé — la
 * vidéo vit SOUS la vue, l'intégration la pose.
 *
 * Les temps sont en SECONDES ; les textes arrivent traduits (`playerLabels.ts`
 * fabrique ceux qui ne dépendent que de la langue).
 */

/** Une image plein cadre : l'image entière, ou une case d'une planche de
 *  vignettes (trickplay Jellyfin) — position et taille en pixels source. */
export interface FrameImage {
  uri: string;
  crop?: { x: number; y: number; width: number; height: number; sheetWidth: number; sheetHeight: number };
}

export interface PlayerMedia {
  /** Le film, ou la série d'un épisode. */
  title: string;
  /** « Saison 1, épisode 3 · Llamigos » — absent pour un film. */
  subtitle?: string;
  /** Le fond de l'écran d'ouverture (Backdrop du film ou de la série). */
  backdropUri?: string;
}

/** L'ouverture du média — l'écran de chargement couvre tout tant qu'elle dure. */
export type PlayerPhase =
  /** Résolution du flux ; `step` : ce qui se fait en ce moment (les jalons PrismCore, tvOS). */
  | { kind: "resolving"; step?: { label: string } | null }
  /** Flux trouvé, première image attendue. `hint` : la ligne discrète d'une
   *  ouverture qui se fait attendre (« Le transcodage peut prendre… »). */
  | { kind: "starting"; hint?: string | null }
  /** `refused` : les droits de lecture du compte refusent (cadenas, une ligne d'aide,
   *  pas de « Réessayer » — réessayer n'y changerait rien). */
  | { kind: "failed"; message: string; refused?: { hint: string } | null }
  | { kind: "playing" };

/** Un passage connu du média (intro, résumé, générique…), en secondes. */
export interface TimelineSegment {
  start: number;
  end: number;
}

export interface PlayerTimeline {
  position: number;
  duration: number;
  /** Jusqu'où le flux est en mémoire. */
  buffered: number;
  /** Les passages que la barre marque d'une coupure (`OsdTimeline`). */
  segments?: TimelineSegment[];
}

export interface PlayerTransport {
  hasPrevious: boolean;
  hasNext: boolean;
  /** Une série : le bouton « Épisodes ». */
  hasEpisodes: boolean;
  seekBackSeconds: number;
  seekForwardSeconds: number;
}

/** L'avance : l'image visée, où, et ce qui va se passer. */
export interface ScrubModel {
  target: number;
  frame?: FrameImage | null;
  /** « Lecture dans 5 s · OK : lire ici » (`scrubSay`) ; sans décompte, le geste seul. */
  say: string;
}

/** Un décompte : ce qui reste, sur combien. */
export interface Countdown {
  remaining: number;
  total: number;
}

/**
 * La pilule de saut — un passage (intro, résumé, aperçu, générique,
 * post-générique), la fin d'un film, ou « aller à l'épisode suivant ».
 * `label` porte déjà son décompte (« Passer l'intro dans 5 s »).
 */
export interface SkipPillModel {
  kind: "segment" | "end" | "next";
  label: string;
  countdown?: Countdown | null;
  /** Le passage part tout seul : « Masquer » est offert, à côté. */
  refusable: boolean;
}

/** La carte « À suivre » du générique. */
export interface UpNextModel {
  imageUri?: string;
  /** « À suivre · S1 · É3 » ; à la fin d'un épisode, « À suivre, saison 1, épisode 3 ». */
  kicker: string;
  title: string;
  /** Le geste et son décompte, « Lire maintenant dans 8 s » ; absent : lecture auto éteinte. */
  countdownLabel?: string;
}

/** « Vous regardez encore ? » — l'encart du coin (`StillWatchingCard`). */
export interface StillWatchingModel {
  /** `asking` : la question et son décompte ; `paused` : la pause est faite. */
  phase: "asking" | "paused";
  title: string;
  /** « La lecture se met en pause dans 42 secondes. » ; en pause, ce qui s'est passé. */
  body: string;
  /** Le temps qui reste avant la pause, et la durée du décompte (la barre). */
  remainingMs: number;
  totalMs: number;
  continueLabel: string;
  pauseLabel: string;
  resumeLabel: string;
}

/** La vraie fin d'un épisode, plein écran. */
export interface EndScreenModel extends UpNextModel {
  overview?: string;
  /** La peau du titre suivant : ses couleurs font le décor. */
  skin: Skin;
  /** « Notez l'épisode que vous venez de voir » ; dans une soirée, ce peut être un film. */
  ask: string;
  /** La note de ce qu'on vient de voir, sur 10 (`null` : pas encore) ; absent : rien à noter. */
  rating?: number | null;
}

export interface SeasonTabModel {
  id: string;
  label: string;
  /** Nombre d'épisodes. */
  count?: number;
}

export interface EpisodeRowModel {
  id: string;
  /** « 3. Llamigos ». */
  title: string;
  /** « Vu · 2:26 », « Encore 12 min · 24:10 », « En cours de visionnage ». */
  note?: string;
  imageUri?: string;
  watched?: boolean;
  /** L'épisode en cours de lecture. */
  current?: boolean;
}

export interface EpisodesPanelModel {
  seriesTitle: string;
  seasons: SeasonTabModel[];
  activeSeasonId: string;
  episodes: EpisodeRowModel[];
  loading?: boolean;
}

export interface TrackOptionModel {
  key: string;
  label: string;
  /** Une seconde ligne : « Dolby Atmos », « 4K · HDR · 42 Mb/s ». */
  detail?: string;
  selected: boolean;
  /** Choisi par le plafond automatique de débit : « Auto », à droite. */
  auto?: boolean;
}

/** « Pistes » : les choix de piste, et rien d'autre. */
export interface TracksPanelModel {
  audio: TrackOptionModel[];
  subtitles: TrackOptionModel[];
}

/** « Réglages » : la qualité de lecture, et ce qui n'est pas un choix de piste. */
export interface SettingsPanelModel {
  quality: TrackOptionModel[];
}

export type PlayerPanel =
  | { kind: "episodes"; episodes: EpisodesPanelModel }
  | { kind: "tracks"; tracks: TracksPanelModel }
  | { kind: "settings"; settings: SettingsPanelModel };

/** Les textes fixes de l'habillage (`playerChromeLabels`). */
export interface PlayerLabels {
  /** « Retour », sur l'écran d'ouverture. */
  back: string;
  play: string;
  pause: string;
  seekBack: string;
  seekForward: string;
  /** La barre, pour un lecteur d'écran. */
  bar: string;
  previous: string;
  next: string;
  episodes: string;
  tracks: string;
  dismiss: string;
  playNow: string;
  /** L'ouverture sans jalon à dire. */
  opening: string;
  retry: string;
  audio: string;
  subtitles: string;
  /** Le bouton et le volet de la qualité (clé `player:settings`). */
  quality: string;
  auto: string;
  /** Sous le titre du volet de la qualité. */
  qualityNote: string;
  /** La fin d'un épisode. */
  leaveEnd: string;
  rate: string;
}

export type { SubtitleCue };
