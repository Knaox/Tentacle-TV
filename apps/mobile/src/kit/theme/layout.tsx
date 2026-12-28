import { createContext, useContext, useMemo, type ReactNode } from "react";
import { View, useWindowDimensions, type StyleProp, type ViewStyle } from "react-native";
import { SafeAreaFrameContext } from "react-native-safe-area-context";

import { TABLET_MIN_WIDTH } from "@/theme/responsive";

/**
 * LES TAILLES : le téléphone, la tablette couchée, la tablette debout (et l'app réduite dans une demi-fenêtre d'iPad, qui
 * redevient un téléphone). Un composant lit `useKitSize()` ; un écran n'en a presque jamais besoin.
 */
export interface KitSize {
  pad: boolean;
  /** Tablette couchée : la colonne est dépliée, les rangées plus larges. */
  wide: boolean;
  width: number;
  height: number;
  /** L'échelle des titres géants : ils suivent la largeur de l'écran (maquette dessinée sur 393 points). */
  unit: number;
}

/**
 * La largeur du VERRE. Celle de la fenêtre, sur une tablette Android couchée, oublie la bande où perce la caméra : la scène
 * s'arrêtait avant le bord et laissait voir la suivante. Pendant une rotation, les deux mesures n'arrivent pas ensemble : on
 * n'écoute le cadre que s'il est déjà dans le même sens.
 */
function useGlassWidth(width: number, height: number): number {
  const frame = useContext(SafeAreaFrameContext);
  return frame !== null && frame.width > frame.height === width > height ? Math.max(frame.width, width) : width;
}

export function useKitSize(): KitSize {
  const { width: free, height } = useWindowDimensions();
  const width = useGlassWidth(free, height);
  return useMemo(() => {
    const pad = Math.min(width, height) >= TABLET_MIN_WIDTH;
    const wide = pad && width > height;
    const unit = pad ? (wide ? 1.37 : 1.27) : Math.min(1.15, Math.min(width, height) / 393);
    return { pad, wide, width, height, unit };
  }, [width, height]);
}

/** Les marges d'une page. La coquille (colonne de l'iPad) pose les siennes ; un panneau les remet à zéro. */
export interface Gutters {
  left: number;
  right: number;
}

const PHONE: Gutters = { left: 20, right: 20 };
const PAD: Gutters = { left: 44, right: 44 };
const NONE: Gutters = { left: 0, right: 0 };

const GutterContext = createContext<Gutters | null>(null);
/** La largeur dans laquelle vit le contenu, quand ce n'est pas celle de l'écran (une feuille, un volet). */
const RoomContext = createContext<number | null>(null);

export function useGutters(): Gutters {
  const { pad } = useKitSize();
  return useContext(GutterContext) ?? (pad ? PAD : PHONE);
}

/** La largeur entre les deux marges : celle qu'un titre peut prendre. */
export function useContentWidth(): number {
  const { width } = useKitSize();
  const { left, right } = useGutters();
  return (useContext(RoomContext) ?? width) - left - right;
}

/** Pose les marges de tout ce qu'il contient, sans rien dessiner : la coquille, une feuille, un volet. */
export function GutterProvider({ left, right, room, children }: Gutters & { room?: number; children: ReactNode }) {
  const value = useMemo(() => ({ left, right }), [left, right]);
  const outer = useContext(RoomContext);
  return (
    <RoomContext.Provider value={room ?? outer}>
      <GutterContext.Provider value={value}>{children}</GutterContext.Provider>
    </RoomContext.Provider>
  );
}

/** Une pièce qui a ses propres bords (un panneau) : ce qu'elle contient ne déborde plus vers ceux de l'écran. */
export function NoGutters({ children }: { children: ReactNode }) {
  return <GutterContext.Provider value={NONE}>{children}</GutterContext.Provider>;
}

/** Un bloc de page, entre ses marges. Une rangée posée dedans déborde d'elle-même jusqu'aux bords. */
export function Gutter({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  const { left, right } = useGutters();
  return <View style={[{ paddingLeft: left, paddingRight: right }, style]}>{children}</View>;
}
