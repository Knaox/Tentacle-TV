import { TV_STAGE } from "@tentacle-tv/theme";
import type { CardModel } from "../../cards/cardTypes";
import type { Skin } from "../../skin/skin";

/**
 * Le modèle de la vue « Recherche » : tout arrive RÉSOLU, textes traduits,
 * images en adresses prêtes, sections dans l'ordre de tv-core
 * (`searchPageSections`). La vue ne connaît ni le moteur, ni Jellyfin, ni le
 * vrai champ de saisie.
 */

/** Le meilleur résultat, toujours un titre. */
export interface SearchTopModel {
  id: string;
  title: string;
  /** Son affiche 2:3. */
  posterUri?: string;
  /** « 1959 · 2 h 16 · Thriller ». */
  meta: string;
  /** Son résumé, dès que sa fiche est lue. */
  overview?: string;
  /** Sa couleur, dès que sa fiche est lue ; d'ici là, celle de la page. */
  skin?: Skin;
}

export interface SearchPersonModel {
  id: string;
  name: string;
  imageUri?: string;
  initials: string;
  /** « Interprétation, 3 titres ». */
  detail: string;
}

export interface SearchFacetModel {
  kind: "genre" | "studio";
  name: string;
  /** « Studio · 14 titres ». */
  detail: string;
}

/** Les rangées d'affiches nues (`.pc`). `absent` : hors de la bibliothèque, en gris. */
export type SearchPosterKey = "titles" | "absent" | "collections";

/**
 * Une section des résultats. Clés de focus : `top` et `person`, les deux
 * grandes lignes ; puis `${key}:${index}`.
 */
export type SearchSectionModel =
  | { key: "top"; top: SearchTopModel }
  | { key: "person"; person: SearchPersonModel }
  | { key: SearchPosterKey; title: string; count?: string; cards: CardModel[] }
  | { key: "people"; title: string; count?: string; people: SearchPersonModel[] }
  | { key: "episodes"; title: string; cards: CardModel[] }
  | { key: "facets"; title: string; facets: SearchFacetModel[] };

/** Ce que la colonne de droite montre quand rien n'est tapé. */
export interface SearchRestModel {
  recentsTitle: string;
  recents: string[];
  genresTitle: string;
  genres: string[];
}

export type SearchContentModel =
  | { kind: "idle"; rest: SearchRestModel }
  /** La première réponse tarde. */
  | { kind: "loading"; label: string }
  | { kind: "empty"; title: string; hint: string }
  | { kind: "results"; sections: SearchSectionModel[] };

export interface SearchInputLabels {
  /** La requête vide, en grand : « Titre, acteur… ». */
  placeholder: string;
  /** Ce que dit le lecteur d'écran sur le champ vide. */
  field: string;
  /** Sous le clavier : par où dicter. */
  dictation: string;
  space: string;
  delete: string;
  clear: string;
  /** Écrit sur la touche qui vide : « Vider ». */
  clearKey: string;
  mic: string;
}

// ─── Les cotes de l'artefact « Mue TV » (`.split`, `.keys`, `.in2`, `.pc`) ──────

export const KEY_SIZE = 63;
export const KEY_GAP = 10;
/** La colonne de la saisie. Six touches en font 428 ; la rangée du bas, 430. */
export const KEYBOARD_WIDTH = 430;
/** Le haut des deux colonnes. */
export const SEARCH_TOP = 84;
export const INPUT_LEFT = TV_STAGE.contentLeft;
/** Le bord gauche de tout ce qui se trouve à droite, et la largeur d'une ligne. */
export const RESULTS_LEFT = 676;
export const RESULTS_WIDTH = 998;
/** La colonne s'arrête à 60 du bord de l'écran : une rangée plus longue y est rognée. */
export const RESULTS_RIGHT = 60;
/** De quoi laisser le cadre blanc de la première affiche, sans rien montrer sous le clavier. */
export const RESULTS_CLIP = 20;
/** L'affiche nue d'une rangée. */
export const TILE = { width: 186, height: 279, radius: 14, gap: 24 } as const;
/** L'affiche du meilleur résultat : l'image se demande à cette taille. */
export const TOP_POSTER = { width: 200, height: 300, radius: 16 } as const;
