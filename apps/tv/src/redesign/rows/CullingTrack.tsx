import { forwardRef, useImperativeHandle, useRef, type ElementRef, type ReactNode } from "react";
import { UIManager, codegenNativeCommands, requireNativeComponent, type HostComponent, type StyleProp, type ViewProps, type ViewStyle } from "react-native";
import { TV_MOTION } from "@tentacle-tv/theme";
import { RENDER } from "../render/renderProfile";

/**
 * La piste d'une rangée défilante, élaguée (`cullOffscreen` du profil de
 * rendu) : sur Android TV, la vue native `TentacleCullTrack` ne met dans sa
 * liste d'affichage que les cartes à l'écran (marge comprise) — toutes restent
 * montées et focalisables, seul le RenderThread ne parcourt plus les autres.
 * Ailleurs (Apple TV), rien : les cartes restent les enfants directs du
 * contenu de la ScrollView, comme avant.
 *
 * Elle s'insère entre le contenu de la ScrollView (qui garde son style : les
 * marges, l'espacement) et les cartes : une ligne, au même espacement — la
 * même mise en page.
 *
 * Elle joue aussi ce qui bouge dans la rangée, sans React ni valeur animée :
 * - `open` : la carte qui s'ouvre, celles qui la suivent, celles qui sont passées
 *   (`OpenRowMotion.kt`). L'ouverture se demande par sa poignée (`TrackHandle`) ;
 * - `underRail` : ce qui passe sous la barre repliée s'efface (`UnderRailFade.kt`,
 *   la règle de `PassingCell`).
 */

const VIEW_NAME = "TentacleCullTrack";

interface NativeTrackProps extends ViewProps {
  pastOpacity?: number;
  pastMs?: number;
  openShift?: number;
  openMs?: number;
  openCurve?: readonly number[];
  underRail?: readonly number[];
}

const NativeTrack: HostComponent<NativeTrackProps> | null =
  RENDER.cullOffscreen && UIManager.getViewManagerConfig(VIEW_NAME) != null ? requireNativeComponent<NativeTrackProps>(VIEW_NAME) : null;

/** Vrai quand la piste élaguée existe sur cet appareil. */
export const CULLING_TRACK = NativeTrack !== null;

type NativeTrackRef = ElementRef<HostComponent<NativeTrackProps>>;

/** Ce qu'on demande à la piste, une fois montée (`TentacleCullTrackManager.receiveCommand`). */
const commands = codegenNativeCommands<{
  openCard: (track: NativeTrackRef, left: number) => void;
  closeCard: (track: NativeTrackRef) => void;
  rewindRow: (track: NativeTrackRef) => void;
}>({ supportedCommands: ["openCard", "closeCard", "rewindRow"] });

export interface TrackHandle {
  /** La carte posée à `left` (points, dans la piste) s'ouvre : son dessin vient d'être monté. */
  openCard(left: number): void;
  closeCard(): void;
  /** La rangée revient à son début : plus aucune carte passée, sans animation. */
  rewind(): void;
}

export interface OpenMotion {
  /** L'opacité d'une carte passée. */
  pastOpacity: number;
  pastMs: number;
  /** Ce que la carte ouverte gagne en largeur : les suivantes glissent d'autant. */
  shift: number;
  openMs: number;
}

export const CullingTrack = forwardRef<TrackHandle, {
  gap: number;
  open?: OpenMotion;
  /** `[disparue à, entière à, opacité]` : le bord gauche d'une carte à l'écran. */
  underRail?: readonly [number, number, number];
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}>(function CullingTrack({ gap, open, underRail, style, children }, handle) {
  const view = useRef<NativeTrackRef>(null);
  useImperativeHandle(handle, () => ({
    openCard: (left) => view.current && commands.openCard(view.current, left),
    closeCard: () => view.current && commands.closeCard(view.current),
    rewind: () => view.current && commands.rewindRow(view.current),
  }), []);
  if (!NativeTrack) return <>{children}</>;
  return (
    <NativeTrack
      ref={view}
      collapsable={false}
      style={[{ flexDirection: "row", gap }, style]}
      pastOpacity={open?.pastOpacity ?? 0}
      pastMs={open?.pastMs}
      openShift={open?.shift}
      openMs={open?.openMs}
      openCurve={TV_MOTION.curve.out}
      underRail={underRail}
    >
      {children}
    </NativeTrack>
  );
});
