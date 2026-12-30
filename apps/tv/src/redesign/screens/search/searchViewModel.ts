import { TV_STAGE } from "@tentacle-tv/theme";
import type { CardModel } from "../../cards/cardTypes";
import type { MetaItem } from "../../hero/MetaLine";
import type { Skin } from "../../skin/skin";

/**
 * Le modèle de la vue « Recherche » — tout arrive RÉSOLU : textes traduits,
 * images en adresses prêtes, marqueurs par le modèle partagé, rangées dans
 * l'ordre de `tvSearchSections` (tv-core). La vue ne connaît ni le moteur,
 * ni Jellyfin, ni le vrai champ de saisie.
 */

/** Une suggestion : la complétion du meilleur résultat, ou une requête proposée. */
export interface SearchSuggestionModel {
  query: string;
  kind: "complete" | "query";
}

/** Le meilleur résultat, quand c'est un titre. */
export interface SearchTopTitleModel {
  kind: "title";
  id: string;
  title: string;
  /** Son affiche 2:3. */
  posterUri?: string;
  /** Sa couleur, quand la réponse porte l'empreinte de son affiche ; sinon celle de la page. */
  skin?: Skin;
  /** « Film · 2008 · ★ 8,5 ». */
  meta: MetaItem[];
  /** Pourquoi il répond (« Avec Keira Knightley ») ; absent quand c'est son titre. */
  reason?: string;
  /** 0 à 1 : une lecture entamée. */
  progress?: number;
}

/** Le meilleur résultat, quand c'est une personne. */
export interface SearchTopPersonModel {
  kind: "person";
  id: string;
  name: string;
  imageUri?: string;
  initials: string;
  /** « Interprétation — 4 titres ». */
  detail: string;
  /** « Voir la filmographie ». */
  action: string;
}

export type SearchTopModel = SearchTopTitleModel | SearchTopPersonModel;

export interface SearchPersonModel {
  id: string;
  name: string;
  imageUri?: string;
  initials: string;
  /** « Interprétation — 4 titres ». */
  detail?: string;
}

export interface SearchFacetModel {
  kind: "genre" | "studio";
  name: string;
  /** « Studio · 14 titres ». */
  detail: string;
}

/** Une rangée de résultats. Les clés de focus : `top`, puis `${key}:${index}`.
 *  `absent` : les titres hors bibliothèque qu'on peut demander (« À demander »),
 *  des cartes grisées (`card.absent`) — seulement quand le serveur sait en demander. */
export type SearchSectionModel =
  | { key: "top"; label: string; top: SearchTopModel }
  | { key: "movies" | "series" | "collections" | "episodes" | "absent"; title: string; count?: string; cards: CardModel[] }
  | { key: "people"; title: string; people: SearchPersonModel[] }
  | { key: "facets"; title: string; facets: SearchFacetModel[] };

/** Une seule phrase au-dessus des rangées. */
export type SearchNoticeModel =
  | { kind: "correction"; lead: string; correction: string }
  | { kind: "partial" | "indexing"; text: string };

/** Ce que la colonne de droite montre sans résultats : ce que le moteur
 *  comprend, les recherches récentes, les genres à parcourir. */
export interface SearchDiscoverModel {
  title: string;
  hint: string;
  recentsTitle: string;
  recents: string[];
  genresTitle: string;
  genres: Array<{ name: string; detail: string }>;
}

export type SearchContentModel =
  | { kind: "idle" | "empty"; discover: SearchDiscoverModel }
  | { kind: "loading"; label: string }
  | {
      kind: "results";
      notice: SearchNoticeModel | null;
      /** La réponse montrée est celle d'une frappe précédente : lisible, atténuée. */
      stale: boolean;
      sections: SearchSectionModel[];
    };

export interface SearchInputLabels {
  /** Le champ vide, en très grand : « Titre, acteur… ». */
  placeholder: string;
  /** Ce que dit le lecteur d'écran sur le champ vide : « Titres, acteurs, genres… ». */
  field: string;
  /** tvOS : où est la dictée (le clavier système, pas un micro de l'app). */
  dictationHint: string;
  space: string;
  delete: string;
  clear: string;
  /** Écrit sur la touche qui vide : « Vider ». */
  clearKey: string;
  mic: string;
}

// ─── La mise en page (« Mue TV », `.split` et `.keys`) ───────────────────────

export const KEY_SIZE = 63;
export const KEY_GAP = 10;
/** Six touches par rangée : A–Z puis 0–9. */
export const KEYBOARD_WIDTH = KEY_SIZE * 6 + KEY_GAP * 5;
/** Le haut des deux colonnes. */
export const SEARCH_TOP = 84;
/** La colonne de saisie commence après la navigation repliée. */
export const INPUT_LEFT = TV_STAGE.contentLeft;
/** Les résultats : après la colonne de saisie et un vrai blanc. */
export const RESULTS_LEFT = INPUT_LEFT + KEYBOARD_WIDTH + 74;
/** La colonne des résultats est rognée un peu avant sa première carte : de
 *  quoi laisser le cadre du focus sans rien montrer sous le clavier quand une
 *  rangée défile. */
export const RESULTS_CLIP = 60;
/** La largeur d'une ligne (meilleur résultat, recherche récente) : les
 *  rangées, elles, vont au bord de l'écran. */
export const RESULTS_WIDTH = 1010;
/** Le portrait d'une personne en meilleur résultat : l'image se demande à cette taille. */
export const TOP_PORTRAIT = 220;
