import type { TrailerPreviewSubject } from "@tentacle-tv/shared";
import type { ArtworkPalette } from "../color/artworkPalette";
import type { IconName } from "../icons/Icon";
import type { MetaItem } from "./MetaLine";

/**
 * Le titre MIS EN AVANT d'une page (la scène de l'Accueil, de « Pour vous ») :
 * son image, son texte et sa couleur ; la bande des titres de la rotation au
 * bas de la scène (`HeroStrip`).
 */

export interface HeroAction {
  label: string;
  icon?: IconName;
  progress?: number;
  focusKey: string;
}

/** Une vignette de la bande : un titre de la rotation, tel que la scène le dira à son tour. */
export interface HeroStripItem {
  id: string;
  title: string;
  /** L'image 16:9 du titre (celle de l'épisode pour une reprise). */
  imageUri?: string;
  /** 0 à 1, une reprise seulement. */
  progress?: number;
  /** Ce qu'il en reste (« 42 min »), une reprise seulement. */
  note?: string;
}

export interface HeroModel {
  id: string;
  kicker?: string;
  /** Pourquoi ce titre est là (« Parce que vous avez aimé … ») : au-dessus du
   *  titre, dans la couleur vive de la page. */
  reason?: string;
  title: string;
  logoUri?: string;
  backdropUri?: string;
  meta: MetaItem[];
  synopsis?: string;
  palette: ArtworkPalette;
  primary: HeroAction;
  secondary?: HeroAction;
  /** Le rond « Ma liste » : plus quand le titre n'y est pas, coche sinon. */
  listToggle?: { label: string; active: boolean; focusKey: string };
  /** Sa place dans la rotation. */
  page?: { index: number; count: number };
  /** Les titres de la rotation, dans l'ordre ; sans : un seul titre, aucune bande. */
  strip?: readonly HeroStripItem[];
  /** Sa bande-annonce, jouée derrière la scène quand la bannière a le focus. */
  trailer?: TrailerPreviewSubject;
}
