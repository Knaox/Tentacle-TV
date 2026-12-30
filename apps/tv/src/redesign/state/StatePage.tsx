import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { BrandMark } from "../brand/BrandMark";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";

/**
 * Une page qui n'a rien à montrer — une liste vide, une panne, une attente :
 * ce qui se passe à gauche, en grand, puis quoi faire ; la mascotte à droite,
 * en pied (`crying` : elle pleure, pour une panne). `children` : les boutons,
 * jamais une page sans rien de focalisable. `details` se lit entre la phrase
 * et les boutons (des heures, une progression) ; `footer`, en petit dessous
 * (une adresse, un détail technique).
 *
 * Transparente : le fond est à la page (`AmbientBackdrop`).
 */
export interface StatePageProps {
  title: string;
  note?: string;
  crying?: boolean;
  /** Où commence le texte : après la barre par défaut ; `STATE_BARE_INSET` pour un écran sans barre. */
  inset?: number;
  details?: ReactNode;
  footer?: ReactNode;
  children?: ReactNode;
}

/** Un écran sans barre. */
export const STATE_BARE_INSET = 140;
/** La largeur du texte : ce qui s'y pose (`details`) la prend entière. */
export const STATE_TEXT_WIDTH = 860;
/** La mascotte : en pied, plus grande que l'écran, coupée par son bord bas. */
const MARK = 1180;
const MARK_CENTER = 1417;

export const StatePage = memo(function StatePage({ title, note, crying = false, inset = TV_STAGE.contentLeft, details, footer, children }: StatePageProps) {
  const skin = useSkin();
  return (
    <View style={styles.page} pointerEvents="box-none">
      <View style={styles.mark} pointerEvents="none">
        <BrandMark size={MARK} crying={crying} />
      </View>
      <View style={[styles.texts, { left: inset }]} pointerEvents="box-none">
        <DisplayTitle max={116} width={STATE_TEXT_WIDTH} lines={3}>{title}</DisplayTitle>
        {note ? <Text style={[styles.note, { color: skin.ink2 }]}>{note}</Text> : null}
        {details ? <View style={styles.details}>{details}</View> : null}
        {children ? <View style={styles.actions}>{children}</View> : null}
        {footer ? <View style={styles.footer}>{footer}</View> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  page: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
  mark: { position: "absolute", left: MARK_CENTER - MARK / 2, top: 80, width: MARK, height: MARK },
  texts: { position: "absolute", top: 0, bottom: 0, width: STATE_TEXT_WIDTH, justifyContent: "center" },
  note: { ...fonts.medium, fontSize: 31, lineHeight: 44, marginTop: 26, maxWidth: 680 },
  details: { marginTop: 36 },
  // Jamais à la ligne : un bouton armé s'élargit (« Confirmer le déjumelage »), et passé dessous GAUCHE n'en revenait plus.
  actions: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 46 },
  footer: { marginTop: 30 },
});
