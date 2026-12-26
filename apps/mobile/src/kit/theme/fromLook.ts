import type { Hex, Palette, PaletteRole, SkinFace } from "./roles";

/**
 * De ce que rend le moteur (`appearance.looks` → `AppearanceColors`) à une peau du kit. Les noms du moteur sont ceux du
 * bureau ; ceux du kit, ceux de la maquette. Une table, et rien d'autre : aucune couleur ne se calcule ici.
 */
const NAMES = {
  bg: "surface0", bg1: "surface1", bg2: "surface2", bg3: "surface3",
  line: "borderSubtle", fill: "fillSubtle", fill2: "fillMedium",
  ink: "textPrimary", ink2: "textSecondary", ink3: "textTertiary",
  key: "accent", onKey: "onAccent", soft: "accentSoft",
  ok: "statusSuccessFg", okBg: "statusSuccessBg", warn: "statusWarningFg", warnBg: "statusWarningBg", bad: "statusErrorFg", badBg: "statusErrorBg",
  glass: "glass", glassBar: "glassBar", glassSolid: "glassSolid", rim: "rim", rim2: "rimSoft",
  scrim: "surfaceOverlay", stage: "stage", badge: "badge", star: "star",
} as const satisfies Record<Exclude<PaletteRole, "onAction">, string>;

/** La part d'`AppearanceColors` que le kit lit. */
export type LookColors = Record<(typeof NAMES)[keyof typeof NAMES], Hex> & { action: { stops: readonly Hex[]; ink: Hex } };
export interface LookLike {
  dark: LookColors;
  light: LookColors;
}

function palette(colors: LookColors): Palette {
  const roles = Object.fromEntries(Object.entries(NAMES).map(([role, name]) => [role, colors[name]])) as Record<keyof typeof NAMES, Hex>;
  return { ...roles, onAction: colors.action.ink, action: colors.action.stops };
}

/** `id` : ce qui distingue cette peau d'une autre (l'identifiant du titre, ou celui du thème et son mode). */
export function faceOfLook(id: string, look: LookLike): SkinFace {
  return { id, dark: palette(look.dark), light: palette(look.light) };
}
