/** Les options d'un écran de `MotionStack`, et ce qu'elles valent une fois résolues. */
import type { StyleProp, ViewStyle } from "react-native";
import type { ParamListBase, StackNavigationState } from "@react-navigation/native";
import type { ScreenProps } from "react-native-screens";
import type { MotionMode } from "./zoomGeometry";

export type { MotionMode };

/** Ce que la coquille montre autour d'un écran : `bar` (barre ou colonne), `none`, ou le champ de recherche. */
export type ChromeKind = "bar" | "search" | "none";

export interface MotionStackOptions {
  /** Le mouvement de l'écran. Absent : `slide`. */
  motion?: MotionMode;
  /** Tirer depuis le bord gauche referme (oui par défaut, sauf `fade`). */
  edge?: boolean;
  /** Tirer vers le bas referme, une fois en haut de la page (oui par défaut pour `zoom` et `rise`). */
  pull?: boolean;
  chrome?: ChromeKind;
  /** La page passe sous la colonne d'iPad et pose ses marges elle-même (`useShellInsets`). Non : posée à côté. */
  bleed?: boolean;
  /** Il s'ouvre sur un grand décor : l'affiche de départ ne se lève que sur lui (`ArrivingArt`). */
  scene?: boolean;
  /** Le nom de l'image d'où il part : `media:<id>`. */
  origin?: (params: Record<string, unknown>) => string | null;
  orientation?: ScreenProps["screenOrientation"];
  contentStyle?: StyleProp<ViewStyle>;
  title?: string;
  // --- Les options de la pile native que les écrans d'aujourd'hui posent encore.
  animation?: string;
  gestureEnabled?: boolean;
  headerShown?: boolean;
  presentation?: string;
}

export type MotionStackEvents = {
  transitionStart: { data: { closing: boolean } };
  transitionEnd: { data: { closing: boolean } };
};

export type MotionStackState = StackNavigationState<ParamListBase>;

export interface ResolvedMotion {
  mode: MotionMode;
  edge: boolean;
  pull: boolean;
}

const RISING = new Set(["modal", "fullScreenModal", "containedModal", "transparentModal", "containedTransparentModal", "formSheet", "pageSheet"]);

/** `root` : le premier écran de la pile, qui ne se referme pas. */
export function resolveMotion(options: MotionStackOptions, root: boolean): ResolvedMotion {
  if (root) return { mode: "none", edge: false, pull: false };
  const mode = options.motion ?? fromNative(options);
  const still = mode === "fade" || mode === "none" || options.gestureEnabled === false;
  return {
    mode,
    edge: !still && options.edge !== false,
    pull: !still && mode !== "slide" && options.pull !== false,
  };
}

function fromNative(options: MotionStackOptions): MotionMode {
  if (options.animation === "none") return "none";
  if (options.animation === "fade") return "fade";
  if (options.presentation && RISING.has(options.presentation)) return "rise";
  return "slide";
}
