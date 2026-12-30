import type { Skin } from "../../../../src/redesign/skin/skin";

/** Un titre de l'artefact, avec les mots de sa propre fiche (`js/data.js`). */
export interface DemoTitle {
  id: string;
  kind: "film" | "series";
  library: "films" | "courts" | "series";
  title: string;
  year: number;
  /** La durée en minutes, décimales comprises (7,73 : 7 min 44 s). */
  minutes: number;
  genres: readonly string[];
  /** Sur 10. */
  rating: number;
  /** Sa place dans le spectre (« Ranger par couleur »). */
  spectrum: number;
  skin: Skin;
  /** Ses images larges (`img/b/<nom>.webp`), la première en tête ; vide : l'affiche seule. */
  backdrops: readonly string[];
  /** Les étiquettes de qualité, telles qu'écrites. */
  quality: readonly string[];
  /** Où l'on en est, en pour cent. */
  percent?: number;
  inList?: boolean;
  favorite?: boolean;
  watched?: boolean;
  /** Hors de la bibliothèque : l'avancement de la demande, 0 si rien n'est demandé. */
  requested?: number;
  director: string;
  cast?: readonly string[];
  music?: string;
  /** Le rôle de Cary Grant (la page « Une personne »). */
  cary?: string;
  overview: string;
  hash: { poster: string; backdrop?: string };
}

export interface DemoEpisode {
  id: string;
  number: number;
  title: string;
  minutes: number;
  year: string;
  percent: number;
  overview: string;
}
