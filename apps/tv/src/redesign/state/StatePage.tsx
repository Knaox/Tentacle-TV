import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { Rise, RiseGroup } from "../motion/rise";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import { StateMascot } from "./StateMascot";

/**
 * Une page qui n'a rien à montrer — une liste vide, une panne, une attente :
 * ce qui se passe à gauche, en grand, puis quoi faire ; la mascotte à droite,
 * en pied (`crying` : elle pleure, pour une panne). `children` : les boutons,
 * jamais une page sans rien de focalisable. `details` se lit entre la phrase
 * et les boutons (des heures, une progression) ; `footer`, en petit dessous.
 *
 * Deux colonnes égales entre les marges, le texte centré dans la hauteur.
 * Transparente : le fond est à la page (`AmbientBackdrop`).
 */
export interface StatePageProps {
  title: string;
  note?: string;
  crying?: boolean;
  /** Où commence le texte : après la barre par défaut ; `STATE_BARE_INSET` pour un écran sans barre. */
  inset?: number;
  /** Ce qui sépare le titre de la phrase, et la phrase des boutons. */
  noteTop?: number;
  actionsTop?: number;
  details?: ReactNode;
  footer?: ReactNode;
  children?: ReactNode;
}

/** Un écran sans barre. */
export const STATE_BARE_INSET = 140;
const RIGHT = 96;
const GUTTER = 60;

/** Les deux colonnes d'une page qui commence à `inset` : la largeur du texte, et l'axe de la mascotte. */
export function stateColumns(inset: number): { width: number; mascot: number } {
  const width = (1920 - inset - RIGHT - GUTTER) / 2;
  return { width, mascot: inset + width + GUTTER + width / 2 };
}

export const StatePage = memo(function StatePage({
  title, note, crying = false, inset = TV_STAGE.contentLeft, noteTop = 26, actionsTop = 46, details, footer, children,
}: StatePageProps) {
  const skin = useSkin();
  const { width, mascot } = stateColumns(inset);
  return (
    <View style={styles.page} pointerEvents="box-none">
      <StateMascot center={mascot} crying={crying} />
      <View style={[styles.texts, { left: inset, width }]} pointerEvents="box-none">
        <RiseGroup>
          <Rise index={0}><DisplayTitle max={116} width={width} lines={3} steady>{title}</DisplayTitle></Rise>
          {note ? <Rise index={1}><Text style={[styles.note, { color: skin.ink2, marginTop: noteTop - 1 }]}>{note}</Text></Rise> : null}
          {details ? <Rise index={2} style={styles.details}>{details}</Rise> : null}
          {children ? <Rise index={3} style={[styles.actions, { marginTop: actionsTop }]}>{children}</Rise> : null}
          {footer ? <Rise index={4} style={styles.footer}>{footer}</Rise> : null}
        </RiseGroup>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  page: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
  texts: { position: "absolute", top: 0, bottom: 0, justifyContent: "center" },
  note: { ...fonts.medium, fontSize: 31, lineHeight: 44, marginBottom: 1, maxWidth: 702 },
  details: { marginTop: 36 },
  // Jamais à la ligne : un bouton armé s'élargit (« Confirmer le déjumelage »), et passé dessous GAUCHE n'en revenait plus.
  actions: { flexDirection: "row", alignItems: "center", gap: 16 },
  footer: { marginTop: 30 },
});
