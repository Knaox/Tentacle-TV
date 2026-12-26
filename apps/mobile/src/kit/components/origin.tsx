import type { ComponentType, ReactElement, ReactNode } from "react";

/**
 * D'OÙ PART UNE IMAGE. `kit/navigation` sait faire d'une affiche une fiche, et l'y ramener ; il lui faut savoir laquelle a
 * été touchée. Une pièce du kit ne l'importe pas (il dessine lui-même avec le kit) : il enregistre ici son enveloppe, une
 * fois, et toute image qui porte un `origin` s'y met.
 */
export interface OriginProps {
  /** `media:<id>`, `album:<id>`, `person:<id>`… */
  id: string;
  /** L'adresse de l'image, pour la prolonger dans l'écran qui s'ouvre. */
  image?: string;
  radius: number;
  children: ReactNode;
}

let Wrapper: ComponentType<OriginProps> | null = null;

/** Au chargement de la coquille, avant le premier écran. */
export function setPictureOrigin(component: ComponentType<OriginProps>): void {
  Wrapper = component;
}

export function withOrigin(origin: string | undefined, image: string, radius: number, picture: ReactElement): ReactElement {
  return origin && Wrapper ? <Wrapper id={origin} image={image || undefined} radius={radius}>{picture}</Wrapper> : picture;
}
