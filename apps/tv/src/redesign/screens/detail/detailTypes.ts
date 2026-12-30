import type { CardModel } from "../../cards/cardTypes";
import type { MetaItem } from "../../hero/MetaLine";

/**
 * Le contrat de la fiche média : tout arrive RÉSOLU par l'intégration, dans les
 * mots de l'artefact « Mue TV ». La vue ne lit jamais `UserData`, ne calcule ni
 * l'épisode à reprendre, ni la saison à ouvrir, ni les marqueurs : elle les
 * reçoit. Seuls les titres de section et les noms des boutons viennent d'elle.
 */

/** Ce que la fiche montre (une collection a sa page à elle, un mur d'affiches). */
export type DetailKind = "movie" | "series" | "episode";

export interface DetailHeaderModel {
  kind: DetailKind;
  /** Le titre de l'œuvre ; celui de l'ÉPISODE sur une fiche d'épisode. */
  title: string;
  /** Épisode : la pastille qui mène à la série (« Caminandes, saison 1, épisode 3 »). */
  seriesLink?: string;
  /** L'année (ou les années), la durée (ou « 1 saison, 3 épisodes »), les genres, trois étiquettes au plus, la note. */
  meta: MetaItem[];
  synopsis?: string;
}

export interface DetailActionsModel {
  /** « Lecture », « Reprendre à 3:18 », « Reprendre l’épisode 3 » ; absent : une série terminée. */
  play?: string | null;
  /** Le titre a une bande-annonce (`useItemTrailer().visible`). */
  trailer?: boolean;
  watchlist: boolean;
  favorite: boolean;
  watched: boolean;
  /** Absent : le titre ne peut pas être noté (pas d'identifiant TMDB). */
  rating?: { score: number | null };
}

/** Une saison dans la bande des pastilles. */
export interface SeasonTabModel {
  id: string;
  /** « Saison 1 », « Spéciaux » — le nom que Jellyfin lui donne. */
  label: string;
  episodeCount?: number;
}

/**
 * Une saison que la bibliothèque n'a PAS, au bout des pastilles (série
 * incomplète, garde ouverte) : son « + » ouvre le volet des saisons.
 */
export interface MissingSeasonTabModel {
  number: number;
  /** « Saison 5 », « Spéciaux ». */
  label: string;
  /** Elle se demande encore (un « + ») ; sinon, elle l'est déjà (un sablier). */
  requestable: boolean;
  /** Où elle en est, dit aux lecteurs d'écran : « À demander », « Demandée ». */
  status: string;
}

export interface EpisodeModel {
  id: string;
  /** Le numéro dans la saison. */
  number?: number;
  title: string;
  /** L'image 16:9 de l'épisode ; absente, la vignette dit son numéro. */
  imageUri?: string;
  /** « Vu · 1:30 », « Encore 1 min · 2:30 », « 2:30 ». */
  meta?: string;
  overview?: string;
  /** 0 à 1 ; absent quand il n'y a rien à reprendre. */
  progress?: number;
  watched?: boolean;
}

export interface EpisodesModel {
  /** Fiche d'épisode : le nom de sa saison, à la place des pastilles. */
  title?: string;
  seasons: SeasonTabModel[];
  /** Les saisons manquantes, au bout de la bande ; absentes : rien à demander. */
  missing?: MissingSeasonTabModel[];
  selectedSeasonId?: string;
  /** `null` : la saison se charge (vignettes fantômes). */
  episodes: EpisodeModel[] | null;
  /** L'épisode sur lequel la rangée s'ouvre (reprise, épisode ouvert). */
  anchorIndex?: number;
}

/** Un métier du générique et ses noms : « un film de » Ian Hubert. */
export interface CreditModel {
  label: string;
  names: string[];
}

/**
 * Le générique, du TEXTE : personne n'y prend le focus. `by` tient sur une
 * ligne (« une série de… produite par… »), `cast` sur ses lignes, puis `music`.
 */
export interface CreditsModel {
  by: CreditModel[];
  cast?: CreditModel;
  music?: CreditModel;
}

export interface ExtraModel {
  id: string;
  title: string;
  /** « VOSTFR », « Extra ». */
  subtitle?: string;
  imageUri?: string;
  /** Vidéo retirée : grisée, « Indisponible ». */
  unavailable?: boolean;
}

export interface SagaModel {
  /** Le nom de la collection. */
  title: string;
  /** « Collection de 8 films, 2 vus ». */
  summary: string;
  cards: CardModel[];
}

/** Les rappels de la fiche : chacun reçoit ce qu'il désigne. */
export interface DetailCallbacks {
  onPlay?: () => void;
  onTrailer?: () => void;
  onToggleWatchlist?: () => void;
  onToggleFavorite?: () => void;
  onToggleWatched?: () => void;
  onRate?: () => void;
  /** Fiche d'épisode : la pastille de la série. */
  onOpenSeries?: () => void;
  onSelectSeason?: (seasonId: string) => void;
  /** Une pastille qui garde le focus : précharger sa saison (`useSeasonBrowser().prefetch`). */
  onFocusSeason?: (seasonId: string) => void;
  /** OK sur une saison manquante : le volet des saisons, sur elle. */
  onRequestSeason?: (number: number) => void;
  onPlayEpisode?: (episode: EpisodeModel) => void;
  onLongPressEpisode?: (episode: EpisodeModel) => void;
  onOpenExtra?: (extra: ExtraModel) => void;
  onOpenSagaCard?: (card: CardModel) => void;
  onLongPressSagaCard?: (card: CardModel) => void;
  /** Un titre « Dans les mêmes eaux ». */
  onOpenCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onRetry?: () => void;
}
