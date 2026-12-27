/**
 * Octave mobile — les mesures des pages. Les marges sont celles du kit (`Gutter`) : les pages d'Octave passent sous la colonne
 * d'une tablette comme celles des films. Une tablette n'est pas un téléphone étiré.
 */
import { useMemo } from "react";
import { useKitSize } from "@/kit";
import { useOctaveChrome } from "../../shell/octaveChrome";

export interface PageMetrics {
  isTablet: boolean;
  /** Largeur d'une carte d'étagère (album, artiste, playlist). */
  card: number;
  /** Ce qu'une page laisse en bas : la barre, le mini-lecteur, le pied de la musique sur tablette. */
  bottomInset: number;
}

export function usePageMetrics(): PageMetrics {
  const { pad } = useKitSize();
  const { bottomInset } = useOctaveChrome();
  return useMemo(() => ({ isTablet: pad, card: pad ? 176 : 144, bottomInset }), [pad, bottomInset]);
}
