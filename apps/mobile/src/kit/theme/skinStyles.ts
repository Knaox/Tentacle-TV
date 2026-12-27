import { useMemo } from "react";
import type { ColorValue } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";

import { ACTION_AT_PARTS, ACTION_DEGREES, gradientOf } from "./gradient";
import { colorNow } from "./mix";
import { ACTION_AT, roleAt, type Role } from "./roles";

// Reanimated ne connaît pas les dégradés (`gradientOf`). Il les peignait bien sur le fil d'interface, puis, faute de les
// avoir dans sa liste, les renvoyait AUSSI au JavaScript à chaque image, qui les reposait une seconde fois : du travail
// pour rien, et une erreur par vue au journal.
Animated.addWhitelistedNativeProps({ experimental_backgroundImage: true });

/**
 * LES STYLES D'UNE PEAU : un par rôle, créés UNE fois par écran et partagés par tous ses composants. Reanimated garde
 * la liste des vues qui portent un style : changer de peau, c'est une couleur calculée par rôle, posée d'un coup sur
 * toutes ces vues, sans un rendu React. Une vue de plus ne coûte ni crochet ni calcul.
 */
export const TEXT_ROLES = ["ink", "ink2", "ink3", "key", "onKey", "onAction", "bg", "ok", "warn", "bad", "star"] as const satisfies readonly Role[];
export const FILL_ROLES = [
  "bg", "bg1", "bg2", "bg3", "line", "fill", "fill2", "ink", "key", "soft", "okBg", "warnBg", "badBg",
  "glass", "glassBar", "glassSolid", "scrim", "stage", "badge",
] as const satisfies readonly Role[];
export const EDGE_ROLES = ["line", "key", "rim2", "bg", "bad"] as const satisfies readonly Role[];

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
  /** Le dégradé du geste principal, pour `ActionGradient` seulement. */
  action: object;
}

export interface SkinSource {
  /** La peau du moment (`pack`), sur le fil d'interface. */
  now: SharedValue<number[]>;
  /** Celle où l'on va, côté JavaScript. */
  rest: () => number[];
}

/**
 * Où commence la palette lue (`baseOf`) : le mode, des deux côtés. D'un mode à l'autre, les couleurs passent de `was` à
 * `value` pendant que `turn` va de 0 à 1 : l'écran ne bascule jamais d'un coup du noir au clair.
 */
export interface SkinBase {
  value: SharedValue<number>;
  was: SharedValue<number>;
  turn: SharedValue<number>;
  rest: () => number;
}

type Prop = "color" | "backgroundColor" | "borderColor";

function useRole({ now, rest }: SkinSource, base: SkinBase, role: Role, prop: Prop) {
  const index = roleAt(role);
  const { value: from, was, turn, rest: restFrom } = base;
  return useAnimatedStyle(() => {
    // Côté JavaScript (le premier rendu d'une vue), la palette d'arrivée se lit sur place : demander sa valeur au
    // fil d'interface l'arrêterait à chaque texte monté.
    const color = _WORKLET ? colorNow(now.value, from.value, was.value, turn.value, index) : rest()[restFrom() + index];
    // Pas de clé calculée dans l'objet (`{ [prop]: … }`) : Reanimated n'emporte pas `prop` sur le fil d'interface.
    const style: Record<string, number> = {};
    style[prop] = color;
    return style as unknown as { [key in Prop]: ColorValue };
  });
}

/**
 * Le bas d'une scène ne suit pas le contenu posé dessus (toujours sombre) mais la PAGE : en sombre il finit à sa couleur,
 * en clair il garde celle du film au lieu de virer au noir.
 */
export interface SkinBases {
  own: SkinBase;
  page: SkinBase;
}
export const baseFor = ({ own, page }: SkinBases, role: Role): SkinBase => (role === "stage" ? page : own);

/** Un rôle après l'autre, toujours dans le même ordre : la règle des crochets tient. */
function useRoles<R extends Role, P extends Prop>(source: SkinSource, bases: SkinBases, roles: readonly R[], prop: P): Styles<R, P> {
  const styles = {} as Record<string, unknown>;
  // eslint-disable-next-line react-hooks/rules-of-hooks -- la liste est une constante du module
  for (const role of roles) styles[role] = useRole(source, baseFor(bases, role), role, prop);
  return styles as Styles<R, P>;
}

export function useSkinStyles(source: SkinSource, bases: SkinBases): SkinStyles {
  const { now, rest } = source;
  const { value: from, was, turn, rest: restFrom } = bases.own;
  const text = useRoles(source, bases, TEXT_ROLES, "color");
  const fill = useRoles(source, bases, FILL_ROLES, "backgroundColor");
  const edge = useRoles(source, bases, EDGE_ROLES, "borderColor");
  const action = useAnimatedStyle(() => {
    const stops = _WORKLET
      ? ACTION_AT_PARTS.map((_, i) => colorNow(now.value, from.value, was.value, turn.value, ACTION_AT + i))
      : rest().slice(restFrom() + ACTION_AT, restFrom() + ACTION_AT + 5);
    return gradientOf(stops, ACTION_AT_PARTS, ACTION_DEGREES) as object;
  });
  // Les poignées de Reanimated ne changent jamais : la valeur du contexte non plus.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(() => ({ text, fill, edge, action }), []);
}
