import type { CardMarkers, QualityBadge, TrailerPreviewSubject } from "@tentacle-tv/shared";
import type { ArtworkPalette } from "../color/artworkPalette";
import type { ArrivalModel } from "../requests/arrivalTypes";

/**
 * Ce qu'une carte reçoit — DÉJÀ résolu par l'intégration : les marqueurs
 * par le modèle partagé (`resolveCardMarkers` / `useCardMarkers`), la
 * progression par l'état de lecture, les images en adresses prêtes. Une
 * carte ne lit jamais `UserData`.
 */
export interface CardModel {
  id: string;
  title: string;
  /** « S2 · É3 — 18 min restantes », « 2019 », « Nouvelle saison · 8 épisodes »… */
  subtitle?: string;
  /**
   * La légende peut prendre deux lignes — ce qu'apporte une carte regroupée
   * des « Derniers ajouts » : son nombre d'épisodes ne se coupe jamais. Une
   * ligne sinon.
   */
  subtitleLines?: 2;
  /** « 1958 · 2 h 08 · Thriller » : la ligne d'infos de la carte ouverte. */
  facts?: string;
  /** Son résumé, quand la liste le savait ; sinon la carte ouverte l'attend (`useCardDetails`). */
  synopsis?: string;
  /** Image 16:9 (Thumb, Backdrop, ou l'image d'un épisode). */
  landscapeUri?: string;
  /** Affiche 2:3 (Primary). */
  posterUri?: string;
  /** Logo du titre, quand l'image 16:9 n'en porte pas déjà un (un Backdrop,
   *  pas un Thumb) : la zone d'aperçu le montre, jamais la carte. */
  logoUri?: string;
  /** Note globale, note perso, Ma liste, favori, vu. */
  markers: CardMarkers;
  /** 0 à 1 ; absent quand il n'y a rien à reprendre (ou titre vu). */
  progress?: number;
  /** Étiquette en haut à gauche : « +3 », « Découverte ». */
  badge?: string;
  /** La phrase dite sous la carte quand elle a le focus — la raison d'une
   *  recommandation (« Parce que vous avez aimé … »). Rendue sous la légende
   *  d'une carte (`CardFocusNote`), ou dans la carte ouverte. */
  focusNote?: string;
  /** Ce qu'il reste à voir (« Encore 18 min »), quand une lecture est en cours :
   *  la carte ouverte le dit à son pied. */
  remaining?: string;
  /** La lumière de l'œuvre : le fond de la page quand la carte a le focus, et
   *  la couleur de la carte ouverte (`skinOfPalette`). */
  palette?: ArtworkPalette;
  /** OK ouvre un mur d'affiches (une collection), pas une fiche : son image ne s'envole pas. */
  opensWall?: true;
  /** Une affiche FANTÔME : son titre n'est pas encore là (`ghostCards`, Android TV). OK n'y fait rien. */
  ghost?: true;
  /** Un titre ABSENT de la bibliothèque : son affiche (TMDB) grisée, et son
   *  badge. Ni marqueurs ni progression : rien de lui n'est dans Jellyfin. */
  absent?: AbsentModel;
  /** La qualité du titre — 4K, Dolby Vision, Dolby Atmos —, montrée au focus
   *  DANS l'image (`CardQualityBadges`). Absente : rien à montrer. */
  quality?: CardQuality;
  /** Ce que la ZONE D'APERÇU montre de ce titre, en grand : son fond (Backdrop,
   *  sans titre incrusté) et son logo lisible sur la scène sombre. Absent : la
   *  zone se rabat sur l'image 16:9 de la carte, puis sur son affiche. */
  billboard?: CardBillboard;
  /** De quoi la zone d'aperçu jouerait la bande-annonce quand le focus de la
   *  carte tient (`trailerPreviewPort`) : le titre de la bibliothèque, ou son
   *  identité TMDB hors bibliothèque. Absent : la zone ne montre que le fond. */
  trailer?: TrailerPreviewSubject;
}

export interface CardBillboard {
  backdropUri?: string;
  logoUri?: string;
}

/**
 * Ce qu'une carte sait de la qualité de son titre : ses badges, quand sa liste
 * portait ses flux ; sinon l'identifiant à lire AU FOCUS (`probe`, par la
 * source de l'intégration — `qualityBadgeSource`). Une série n'a que le
 * premier cas : rien ne se demande pour elle.
 */
export type CardQuality = { badges: readonly QualityBadge[] } | { probe: string };

/**
 * Ce que dit le badge d'un titre absent : « Pas dans la bibliothèque », ou —
 * quand le serveur sait demander des titres — l'état de sa demande. Le ton
 * choisit la couleur du texte et le glyphe, jamais le seul porteur du sens.
 */
export type AbsentTone = "neutral" | "pending" | "active" | "ready" | "blocked";

export interface AbsentModel {
  /** Le mot du badge ; pour une demande du compte (`arrival`), le mot de son
   *  état seul — la carte y ajoute le pour cent à l'instant. */
  label: string;
  tone: AbsentTone;
  /** 0 à 1 : une demande en cours, sa progression. */
  progress?: number;
  /** Une demande du COMPTE : l'affiche arrive façon Apple — grise, elle se
   *  colore au prorata de l'avancement, le camembert au centre. */
  arrival?: ArrivalModel;
  /** L'affiche garde ses COULEURS au repos — une recommandation : grise, une
   *  page de suggestions entière le serait, et ne donnerait envie de rien.
   *  Le badge dit seul l'absence. Ailleurs (recherche, saga), grise au repos ;
   *  toujours en couleurs au focus. */
  inColor?: boolean;
  /** Son résumé, quand l'extension le donne (`TitleState.overview`) : la carte
   *  ouverte le montre comme celui d'un titre de la bibliothèque. */
  overview?: string;
}

export const EMPTY_MARKERS: CardMarkers = { communityRating: null, userScore: null, statuses: [], device: null };
