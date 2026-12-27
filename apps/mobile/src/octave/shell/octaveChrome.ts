/**
 * Octave (mobile) — ce que la COQUILLE de l'app occupe autour des pages : la colonne (tablette), et le bas : la barre, le
 * mini-lecteur, ou le pied de la musique sur tablette. Une page défile dessous et laisse seulement cette marge à son contenu.
 */
import { createContext, useContext } from "react";

export interface OctaveChrome {
  /** Ce que la colonne prend à gauche (0 sur téléphone). */
  columnWidth: number;
  /** Ce qu'une page laisse en bas de son défilement. */
  bottomInset: number;
}

export const OctaveChromeContext = createContext<OctaveChrome>({ columnWidth: 0, bottomInset: 24 });

export function useOctaveChrome(): OctaveChrome {
  return useContext(OctaveChromeContext);
}
