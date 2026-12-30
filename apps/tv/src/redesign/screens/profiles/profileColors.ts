import type { FamilyProfileColor } from "@tentacle-tv/shared";

/**
 * Les couleurs d'un profil de la Famille : le contrat n'en donne que les
 * NOMS (`FAMILY_PROFILE_COLORS`), chaque client les peint. Les mêmes teintes
 * que le web (`apps/web/src/family/profileColors.ts`) : un profil a sa
 * couleur partout. Deux teintes profondes en dégradé, sous une initiale
 * blanche — chaque paire tient 4,5:1 contre le blanc à son point le plus clair.
 */
export const PROFILE_COLOR_STOPS: Record<FamilyProfileColor, readonly [string, string]> = {
  violet: ["#6d28d9", "#7c3aed"],
  pink: ["#be185d", "#db2777"],
  blue: ["#1d4ed8", "#2563eb"],
  teal: ["#0f766e", "#0d9488"],
  green: ["#15803d", "#16a34a"],
  amber: ["#a16207", "#b45309"],
  orange: ["#c2410c", "#ea580c"],
  red: ["#b91c1c", "#dc2626"],
};

export function profileStops(color: FamilyProfileColor | null | undefined): readonly [string, string] {
  return (color && PROFILE_COLOR_STOPS[color]) || PROFILE_COLOR_STOPS.violet;
}

/** La première lettre (ou le premier signe) du nom, en capitale. */
export function initialOf(name: string): string {
  const first = Array.from(name.trim())[0];
  return first ? first.toUpperCase() : "?";
}

/**
 * Le nuancier d'un nouvel invité, dans l'ordre où on le lit : chaque couleur en
 * aplat, à la même clarté — assez clair pour la coche sombre de celle qui est
 * retenue.
 */
export const PROFILE_SWATCHES: ReadonlyArray<{ color: FamilyProfileColor; tint: string }> = [
  { color: "violet", tint: "#a57fed" },
  { color: "teal", tint: "#00afd4" },
  { color: "green", tint: "#32b364" },
  { color: "amber", tint: "#c48f00" },
  { color: "orange", tint: "#ea6e52" },
  { color: "red", tint: "#e86885" },
  { color: "pink", tint: "#d76cb7" },
  { color: "blue", tint: "#6095fa" },
];
