import { type ReactNode } from "react";
import { StyleSheet, View, useWindowDimensions } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { BottomSheet } from "@/components/ui/BottomSheet";
import { EdgeKeyboardArea } from "@/components/ui/EdgeKeyboardArea";
import type { WtPlayerChrome } from "./useWtPlayerChrome";
import { WtSheetLayer } from "../WtSheetLayer";
import { PLAYER, TABLET_MIN_WIDTH } from "@/theme";
import {
  groupPanelLayout, OVERLAY_PANEL_WIDTH, SIDE_PANEL_WIDTH, videoHeightAbove,
} from "@tentacle-tv/shared";

/**
 * Le cadre du lecteur en séance : la vidéo (`children`) et, ouvert, le
 * panneau du groupe à la place que lui donne `groupPanelLayout` — colonne à
 * droite (iPad paysage), dessous (iPad portrait), par-dessus à droite
 * (téléphone paysage), feuille du bas (téléphone portrait). Hors séance ou
 * panneau fermé, la vidéo seule, exactement comme avant : l'arbre de la
 * vidéo ne change jamais de parent (aucun rechargement à l'ouverture).
 * En séance, il porte aussi les feuilles du groupe et l'affinité
 * (`WtSheetLayer`) : présentées depuis le lecteur, pas depuis la racine
 * qu'il recouvre.
 *
 * Le clavier du chat s'évite ICI, une fois : la feuille monte avec lui, les trois autres places (`EdgeKeyboardArea`) se replient
 * au-dessus. Elles partent du bord de l'écran ; posé dans le chat, l'évitement se mesurait depuis son parent, croyait le clavier
 * plus bas, et le champ restait dessous.
 */
export function WtPlayerFrame({ chrome, children }: {
  chrome: Pick<WtPlayerChrome, "active" | "open" | "close" | "panel">;
  children: ReactNode;
}) {
  const { active, open, close: onClose, panel } = chrome;
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const layout = groupPanelLayout(width, height, TABLET_MIN_WIDTH);
  const side = open && layout === "side";
  const below = open && layout === "below";

  return (
    <View style={[st.root, below && st.column]}>
      <View style={below ? { height: videoHeightAbove(width, height) + insets.top } : st.video}>{children}</View>
      {side && (
        <EdgeKeyboardArea style={[st.side, { width: SIDE_PANEL_WIDTH + insets.right, paddingRight: insets.right, paddingTop: insets.top }]}>
          {panel}
        </EdgeKeyboardArea>
      )}
      {below && (
        <EdgeKeyboardArea style={st.below}>
          {/* La marge du bas est à l'intérieur : la zone pose la sienne à sa place. */}
          <View style={[st.fill, { paddingBottom: insets.bottom }]}>{panel}</View>
        </EdgeKeyboardArea>
      )}
      {open && layout === "overlay" && (
        <EdgeKeyboardArea style={[st.overlay, { width: OVERLAY_PANEL_WIDTH + insets.right, paddingRight: insets.right }]}>
          {panel}
        </EdgeKeyboardArea>
      )}
      {layout === "sheet" && (
        <BottomSheet visible={open} onClose={onClose} snapPoints={[0.55, 0.9]} avoidKeyboard>
          <View style={[st.fill, st.rounded]}>{panel}</View>
        </BottomSheet>
      )}
      {active && <WtSheetLayer />}
    </View>
  );
}

const st = StyleSheet.create({
  root: { flex: 1, flexDirection: "row", backgroundColor: PLAYER.bg },
  column: { flexDirection: "column" },
  video: { flex: 1 },
  side: { borderLeftWidth: StyleSheet.hairlineWidth, borderLeftColor: PLAYER.borderSubtle },
  below: { flex: 1, borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: PLAYER.borderSubtle },
  // Par-dessus la vidéo : OPAQUE — à 90 %, les commandes du lecteur se lisaient au travers.
  overlay: { position: "absolute", top: 0, right: 0, bottom: 0, backgroundColor: PLAYER.bg },
  fill: { flex: 1 },
  rounded: { borderRadius: 16, overflow: "hidden" },
});
