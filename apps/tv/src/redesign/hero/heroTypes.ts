import type { ArtworkPalette } from "../color/artworkPalette";
import type { MetaItem } from "./MetaLine";

/**
 * La SCÈNE d'une page (l'Accueil, « Pour vous ») : le titre qu'elle montre —
 * son image, son texte, sa couleur — et la bande qui la commande.
 */

/** Une vignette de la bande : un titre que la scène montrera quand le focus y sera. */
export interface HeroStripItem {
  id: string;
  title: string;
  /** L'image 16:9 du titre (celle de l'épisode pour une reprise). */
  imageUri?: string;
  /** 0 à 1, une reprise seulement. */
  progress?: number;
  /** Ce qu'il en reste (« 42 min »), une reprise seulement. */
  note?: string;
  /** Ses couleurs : la fiche que OK ouvre les porte aussitôt (une suggestion). */
  palette?: ArtworkPalette;
}

/** Ce que fait OK sur la vignette (tv-core `cards/cardPress`, surface `hero`). */
export type HeroPress = "play" | "detail" | "request";

export interface HeroModel {
  /** Le titre montré : le texte change d'un bloc avec lui. */
  id: string;
  /** Pourquoi il est là (« 94 % pour vous, parce que vous avez aimé … ») : au-dessus du titre, dans la couleur vive. */
  reason?: string;
  title: string;
  backdropUri?: string;
  meta: MetaItem[];
  synopsis?: string;
  /** Sa couleur : celle de toute la page. */
  palette: ArtworkPalette;
  press: HeroPress;
  /** Les titres de la bande : toutes les reprises, ou cinq suggestions — un seul, une bande d'une vignette. */
  strip: readonly HeroStripItem[];
  /** La vignette montrée. */
  index: number;
}
