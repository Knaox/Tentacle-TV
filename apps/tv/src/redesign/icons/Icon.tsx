import { memo } from "react";
import Svg, { Path } from "react-native-svg";
import { DRAWN, GLYPHS, type IconName } from "./iconPaths";

export type { IconName } from "./iconPaths";

/** L'épaisseur du trait de Phosphor « regular » (16 / 256), à la grille 24. */
const LINE = 1.7;

/**
 * Un pictogramme de l'app, à la couleur et à la taille voulues (Phosphor).
 * `filled` : le dessin plein — l'état posé (signet, cœur, étoile, entrée
 * courante de la barre).
 */
export const Icon = memo(function Icon({
  name,
  size = 28,
  color,
  filled = false,
}: {
  name: IconName;
  size?: number;
  color: string;
  /** Sans effet : la graisse est dans le dessin. Reste accepté pour les appels d'avant. */
  strokeWidth?: number;
  filled?: boolean;
}) {
  if (name in DRAWN) {
    return (
      <Svg width={size} height={size} viewBox="0 0 24 24">
        {DRAWN[name as keyof typeof DRAWN].map((d) => (
          <Path key={d} d={d} fill="none" stroke={color} strokeWidth={LINE} strokeLinecap="round" strokeLinejoin="round" />
        ))}
      </Svg>
    );
  }
  return (
    <Svg width={size} height={size} viewBox="0 0 256 256">
      <Path d={GLYPHS[name as keyof typeof GLYPHS][filled ? 1 : 0]} fill={color} />
    </Svg>
  );
});
