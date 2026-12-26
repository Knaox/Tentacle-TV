import { useMemo } from "react";
import type { ColorValue } from "react-native";
import { processColor, useAnimatedProps, useAnimatedStyle, type SharedValue } from "react-native-reanimated";

import { toCss } from "./mix";
import { ACTION_AT, roleAt, type Role } from "./roles";

/**
 * LES STYLES D'UNE PEAU : un par rôle, créés UNE fois par écran et partagés par tous ses composants. Reanimated garde
 * la liste des vues qui portent un style : changer de peau, c'est une couleur calculée par rôle, posée d'un coup sur
 * toutes ces vues, sans un rendu React. Une vue de plus ne coûte ni crochet ni calcul.
 */
export const TEXT_ROLES = ["ink", "ink2", "ink3", "key", "onKey", "onAction", "bg", "ok", "warn", "bad"] as const satisfies readonly Role[];
export const FILL_ROLES = [
  "bg", "bg1", "bg2", "bg3", "line", "fill", "fill2", "ink", "key", "soft", "okBg", "warnBg", "badBg",
  "glass", "glassBar", "glassSolid", "scrim", "stage", "badge",
] as const satisfies readonly Role[];
export const EDGE_ROLES = ["line", "key", "rim2", "bg"] as const satisfies readonly Role[];

export type TextRole = (typeof TEXT_ROLES)[number];
export type FillRole = (typeof FILL_ROLES)[number];
export type EdgeRole = (typeof EDGE_ROLES)[number];

type Styles<R extends string, K extends string> = Record<R, { [key in K]: ColorValue }>;

export interface SkinStyles {
  /** `color` : un texte, une icône (elle est une lettre). */
  text: Styles<TextRole, "color">;
  /** `backgroundColor`. */
  fill: Styles<FillRole, "backgroundColor">;
  /** `borderColor`. */
  edge: Styles<EdgeRole, "borderColor">;
  /** Les props d'un dégradé animé (`SkinGradient`) : le geste principal. */
  action: { colors: ColorValue[] };
}

export interface SkinSource {
  /** La peau du moment (`pack`), sur le fil d'interface. */
  now: SharedValue<number[]>;
  /** Celle où l'on va, côté JavaScript. */
  rest: () => number[];
}

/** Où commence la palette lue (`baseOf`) : le mode, des deux côtés. */
export interface SkinBase {
  value: SharedValue<number>;
  rest: () => number;
}

type Prop = "color" | "backgroundColor" | "borderColor";

function useRole({ now, rest }: SkinSource, base: SkinBase, role: Role, prop: Prop) {
  const index = roleAt(role);
  const { value: from, rest: restFrom } = base;
  return useAnimatedStyle(() => {
    // Côté JavaScript (le premier rendu d'une vue), la palette d'arrivée se lit sur place : demander sa valeur au
    // fil d'interface l'arrêterait à chaque texte monté.
    const color = _WORKLET ? now.value[from.value + index] : rest()[restFrom() + index];
    // Pas de clé calculée dans l'objet (`{ [prop]: … }`) : Reanimated n'emporte pas `prop` sur le fil d'interface.
    const style: Record<string, number> = {};
    style[prop] = color;
    return style as unknown as { [key in Prop]: ColorValue };
  });
}

/** Un rôle après l'autre, toujours dans le même ordre : la règle des crochets tient. */
function useRoles<R extends Role, P extends Prop>(source: SkinSource, base: SkinBase, roles: readonly R[], prop: P): Styles<R, P> {
  const styles = {} as Record<string, unknown>;
  // eslint-disable-next-line react-hooks/rules-of-hooks -- la liste est une constante du module
  for (const role of roles) styles[role] = useRole(source, base, role, prop);
  return styles as Styles<R, P>;
}

export function useSkinStyles(source: SkinSource, base: SkinBase): SkinStyles {
  const { now, rest } = source;
  const { value: from, rest: restFrom } = base;
  const text = useRoles(source, base, TEXT_ROLES, "color");
  const fill = useRoles(source, base, FILL_ROLES, "backgroundColor");
  const edge = useRoles(source, base, EDGE_ROLES, "borderColor");
  const action = useAnimatedProps(() => {
    if (!_WORKLET) {
      const at = restFrom() + ACTION_AT;
      return { colors: rest().slice(at, at + 5).map(toCss) as unknown[] };
    }
    const at = from.value + ACTION_AT;
    return { colors: now.value.slice(at, at + 5).map((color) => processColor(color)) as unknown[] };
  }) as unknown as SkinStyles["action"];
  // Les poignées de Reanimated ne changent jamais : la valeur du contexte non plus.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(() => ({ text, fill, edge, action }), []);
}
