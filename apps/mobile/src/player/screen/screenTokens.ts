/** Les mesures du lecteur (maquette « Mue mobile », le lecteur) : la même mise en page pour toutes ses pièces. */
import { useMemo } from "react";
import { useKitSize } from "@/kit";
import { useChromeInsets } from "../chrome/useChromeInsets";

/** Le fond d'une commande posée sur l'image : du graphite, sans flou — un flou recomposerait la vidéo à chaque image. */
export const GRAPHITE_FILL = "rgba(38, 38, 41, 0.62)";
/** Une carte à lire par-dessus l'image. */
export const GRAPHITE_CARD = "rgba(26, 26, 28, 0.94)";

export interface PlayerLayout {
  pad: boolean;
  /** L'écran est plus large que haut. */
  land: boolean;
  width: number;
  height: number;
  /** Les bords où rien ne passe. */
  top: number;
  bottom: number;
  left: number;
  right: number;
  /** Les boutons du milieu, celui de lecture, l'écart entre eux. */
  round: number;
  play: number;
  gap: number;
  /** Ce que la rangée du haut et le bloc du bas occupent, bords compris : un avis se pose sous l'une, un bouton sur l'autre. */
  headBottom: number;
  footTop: number;
  /**
   * Le bas d'un sous-titre, commandes montrées. Couché, juste au-dessus du trait : les temps n'en prennent que les bords, il
   * tient au milieu. Debout, au-dessus des temps : une réplique y prend toute la largeur.
   */
  subtitleFloor: number;
}

/** Un téléphone couché garde l'écart de la maquette : hors de l'îlot, et la barre se tient à deux pouces. Un petit écran n'a pas cette place à donner. */
const LAND_SIDE = { wide: 62, small: 40 } as const;
const SMALL_LAND = 700;

/** `beside` : le film partage l'écran avec le panneau d'une soirée ; il lui reste cette place, contre le haut et la gauche. */
export function usePlayerLayout(beside: { width: number; height: number } | null = null): PlayerLayout {
  const screen = useKitSize();
  const { pad } = screen;
  const width = beside?.width ?? screen.width;
  const height = beside?.height ?? screen.height;
  const shared = beside !== null;
  const insets = useChromeInsets();
  return useMemo(() => {
    const land = width > height;
    const side = pad ? 34 : shared ? 18 : land ? LAND_SIDE[width < SMALL_LAND ? "small" : "wide"] : 18;
    const top = insets.top + (!shared && (pad || land) ? 6 : 0);
    const bottom = (shared && height < screen.height ? 0 : insets.bottom) + (pad ? 10 : 2);
    // Les outils : debout, l'icône sur son nom.
    const tools = land || pad ? 40 : 54;
    return {
      pad, land, width, height, top, bottom,
      left: Math.max(side, insets.left), right: shared ? side : Math.max(side, insets.right),
      round: pad ? 72 : shared ? 48 : 58, play: pad ? 96 : shared ? 60 : 76, gap: pad ? 60 : land ? (shared ? 30 : 56) : 34,
      headBottom: top + 58,
      // Les temps (20), la barre (44, son trait au milieu), les outils.
      footTop: bottom + 20 + 44 + tools,
      subtitleFloor: bottom + tools + (land || pad ? 22 + 8 : 44 + 20 + 4),
    };
  }, [pad, width, height, shared, screen.height, insets.top, insets.bottom, insets.left, insets.right]);
}
