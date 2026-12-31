import type { ReactNode } from "react";
import { UIManager, requireNativeComponent, type ColorValue, type HostComponent, type StyleProp, type ViewProps, type ViewStyle } from "react-native";
import { RENDER } from "../render/renderProfile";

/**
 * Le CADRE BLANC tracé par le natif (Android TV, `TentacleFocusFace.kt`) : la
 * vue de l'image le dessine autour d'elle dans l'image même où sa cible prend le
 * focus. React n'a donc rien à redessiner quand le focus passe d'une carte à
 * l'autre, et la carte visée se voit même quand le fil JavaScript est pris.
 *
 * Là où il existe, une carte ne lit son focus qu'une fois POSÉ (`useFocusRest`) :
 * pour s'ouvrir, pour rendre ses couleurs à une affiche grise. Apple TV, où
 * l'image grossit, se penche et brille : rien ne change, tout passe par React.
 */
const VIEW_NAME = "TentacleFocusFace";

export interface FocusFaceProps extends ViewProps {
  ringRadius?: number;
  ringWidth?: number;
  ringGap?: number;
  ringColor?: ColorValue;
  /** L'échelle de l'image, OK enfoncé. */
  pressedScale?: number;
  pressMs?: number;
  style?: StyleProp<ViewStyle>;
  children?: ReactNode;
}

export const NativeFocusFace: HostComponent<FocusFaceProps> | null =
  !RENDER.travel && UIManager.getViewManagerConfig(VIEW_NAME) != null ? requireNativeComponent<FocusFaceProps>(VIEW_NAME) : null;

/** Le natif dit le focus d'une carte : elle ne se redessine pas pour lui. */
export const NATIVE_RING: boolean = NativeFocusFace !== null;
