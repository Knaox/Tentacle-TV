import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { GlassSurface } from "../glass/GlassSurface";
import { useOverlayArrival } from "../motion/useOverlayArrival";
import { FOCUS_SCALES } from "../render/focusScale";
import { OVERLAY_VEIL, type Skin } from "../skin/skin";
import { SkinProvider, useSkin } from "../skin/SkinProvider";
import { fonts, text } from "../theme/tokens";

/**
 * LE VOLET : tout ce qui se pose par-dessus une page — actions, filtres, tri,
 * choix, pistes, épisodes, saisons. À droite, 720 points, du verre sur Apple TV
 * et un panneau plein sur Android TV ; un voile assombrit la page derrière.
 *
 * Il DESSINE seulement : la `Modal`, le focus piégé, le Retour et la sortie
 * restent à qui le monte (`motion/FadingModal`, le lecteur). Il glisse depuis
 * la droite à son montage. `children` occupe la hauteur restante : à lui de
 * défiler (`ScrollView`) s'il déborde. `skin` : la peau du titre concerné ;
 * sans elle, celle de la page.
 */
export interface SidePanelProps {
  title?: string;
  note?: string;
  /** À la place du titre : un en-tête à soi (l'affiche d'un film et son nom). */
  header?: ReactNode;
  skin?: Skin;
  children: ReactNode;
}

export const SIDE_PANEL = { width: 720, inset: 24, radius: 44, padX: 32, padTop: 44, padBottom: 40 } as const;
/** La largeur offerte au contenu du volet. */
export const SIDE_PANEL_INNER = SIDE_PANEL.width - 2 * SIDE_PANEL.padX;

/** D'où il vient : de loin et sur un ressort sur Apple TV, de près ailleurs. */
const SLIDE = FOCUS_SCALES ? 420 : 120;

export const SidePanel = memo(function SidePanel({ skin, ...props }: SidePanelProps) {
  return skin ? <SkinProvider skin={skin}><Panel {...props} /></SkinProvider> : <Panel {...props} />;
});

function Panel({ title, note, header, children }: Omit<SidePanelProps, "skin">) {
  const skin = useSkin();
  const { veil, body } = useOverlayArrival("x", SLIDE);
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.veil, veil]} />
      <Animated.View style={[styles.place, body]}>
        <GlassSurface radius={SIDE_PANEL.radius} tone="strong" style={styles.panel}>
          {header ?? (title ? (
            <View style={styles.header}>
              <Text style={[text.d2, { color: skin.ink }]} numberOfLines={2}>{title}</Text>
              {note ? <Text style={[styles.note, { color: skin.ink3 }]}>{note}</Text> : null}
            </View>
          ) : null)}
          <View style={styles.body}>{children}</View>
        </GlassSurface>
      </Animated.View>
    </View>
  );
}

const styles = StyleSheet.create({
  veil: { backgroundColor: OVERLAY_VEIL },
  place: { position: "absolute", right: SIDE_PANEL.inset, top: SIDE_PANEL.inset, bottom: SIDE_PANEL.inset, width: SIDE_PANEL.width },
  panel: {
    flex: 1,
    overflow: "hidden",
    paddingHorizontal: SIDE_PANEL.padX,
    paddingTop: SIDE_PANEL.padTop,
    paddingBottom: SIDE_PANEL.padBottom,
  },
  header: { paddingHorizontal: 20, marginBottom: 26 },
  note: { ...fonts.medium, fontSize: 25, lineHeight: 34, marginTop: 8 },
  body: { flex: 1 },
});
