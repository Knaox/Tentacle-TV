import type { SheetActionKind } from "@tentacle-tv/tv-core";
import type { ArtworkPalette } from "../../color/artworkPalette";
import type { ArrivalModel } from "../../requests/arrivalTypes";

/**
 * Ce que fait une ligne du volet : les actions du modèle partagé, dans leur
 * ordre, plus celles du salon (tv-core `cards/sheetActions`). La note n'en est
 * pas une : elle a son échelle, au-dessus.
 */
export type { SheetActionKind } from "@tentacle-tv/tv-core";

export interface SheetActionModel {
  kind: SheetActionKind;
  /** Le nom écrit sur la ligne, le même dans tous les états (« Ma liste »). */
  name: string;
  /** Ce que fera le geste, pour le lecteur d'écran (« Retirer de ma liste »). */
  label: string;
  /** Sous la lecture : la position (« à 3:10 »), l'épisode (« S1 · É3 »). */
  detail?: string | null;
  /** Un état posé : son pictogramme se remplit. */
  active?: boolean;
}

export interface SheetHeaderModel {
  title: string;
  /** « 2019 · 8 min », « 2013 · Série », « S1 · É3 · Llamigos ». */
  subtitle?: string | null;
  /** L'affiche ; celle de la série pour un épisode. */
  imageUri?: string;
  /** Les couleurs de l'œuvre : le volet les porte ; sans elles, celles de la marque. */
  palette?: ArtworkPalette;
  /** Un titre que le compte a demandé : son affiche arrive comme sur sa carte
   *  (grise, puis sa couleur, le camembert au centre), et la ligne y ajoute
   *  l'avancement à l'instant. */
  arrival?: ArrivalModel;
}

export interface SheetRatingModel {
  /** La note posée, sur 10 ; `null` : aucune. */
  current: number | null;
  /** La note ou ce qu'elle vise se résout encore (la liste des notes, la
   *  série d'un épisode) : l'échelle attend, « … », rien ne s'y focalise. */
  pending?: boolean;
}
