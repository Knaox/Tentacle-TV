/**
 * LE THÈME AU REPOS : ce que porte un écran quand aucun film ne le vêt. Demandé une fois pour toute l'app et redemandé quand
 * le profil en choisit un autre ; chaque `SkinProvider` sans peau à lui le suit. `frame` : la barre et la colonne.
 */
import { useSyncExternalStore } from "react";
import { INK } from "./inkFace";
import type { SkinFace } from "./roles";

export type RestingPlace = "page" | "frame";

let faces: Readonly<Record<RestingPlace, SkinFace>> = { page: INK, frame: INK };
const watchers = new Set<() => void>();
const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };

export function setRestingFaces(page: SkinFace, frame: SkinFace): void {
  if (faces.page === page && faces.frame === frame) return;
  faces = { page, frame };
  watchers.forEach((tell) => tell());
}

export const useRestingFace = (place: RestingPlace): SkinFace => useSyncExternalStore(watch, () => faces[place], () => faces[place]);
