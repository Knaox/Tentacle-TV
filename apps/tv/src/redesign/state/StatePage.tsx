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
 * jamais une page sans rien de focalisable.
 *
 * Transparente : le fond est à la page (`AmbientBackdrop`).
 */
export interface StatePageProps {
  title: string;
  note?: string;
  crying?: boolean;
  /** Où commence le texte : après la barre par défaut ; 140 pour un écran sans barre. */
  inset?: number;
  children?: ReactNode;
}

/** L'écran sans barre de l'artefact (`.bare .state`). */
export const STATE_BARE_INSET = 140;
const TEXT_WIDTH = 860;
const MARK = 980;

export const StatePage = memo(function StatePage({ title, note, crying = false, inset = TV_STAGE.contentLeft, children }: StatePageProps) {
  const skin = useSkin();
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <View style={styles.mark} pointerEvents="none">
        <BrandMark size={MARK} crying={crying} />
      </View>
      <View style={[styles.texts, { left: inset }]} pointerEvents="box-none">
        <DisplayTitle max={116} width={TEXT_WIDTH} lines={3}>{title}</DisplayTitle>
        {note ? <Text style={[styles.note, { color: skin.ink2 }]}>{note}</Text> : null}
        {children ? <View style={styles.actions}>{children}</View> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  mark: { position: "absolute", right: 0, top: (1080 - MARK) / 2 + 40, width: MARK, height: MARK },
  texts: { position: "absolute", top: 0, bottom: 0, width: TEXT_WIDTH, justifyContent: "center" },
  note: { ...fonts.medium, fontSize: 31, lineHeight: 44, marginTop: 26, maxWidth: 640 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 16, marginTop: 46 },
});
