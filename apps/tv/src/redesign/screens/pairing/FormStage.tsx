import type { ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { BrandMark } from "../../brand/BrandMark";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts, text } from "../../theme/tokens";

/**
 * Une étape où l'on SAISIT (l'adresse, les identifiants) : le titre, ce qu'on
 * demande, les champs et les boutons à gauche ; la mascotte à droite, en peine
 * quand l'étape a échoué. Au pied, comment saisir avec cette télécommande.
 */
const LEFT = 140;
const WIDTH = 812;
/** La mascotte sort par le bas de l'écran, comme sur l'artefact. */
const MARK = 1180;

export function FormStage({ title, note, crying = false, hint, children }: {
  title: string;
  note: string;
  crying?: boolean;
  hint: string;
  children: ReactNode;
}) {
  const skin = useSkin();
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <View style={styles.mark} pointerEvents="none">
        <BrandMark size={MARK} crying={crying} />
      </View>
      <View style={styles.column} pointerEvents="box-none">
        <DisplayTitle max={116} width={WIDTH} lines={2}>{title}</DisplayTitle>
        <Text style={[styles.note, { color: skin.ink2 }]}>{note}</Text>
        {children}
        <View style={styles.hint}>
          <Icon name="remote" size={30} color={skin.ink3} />
          <Text style={[text.small, styles.hintText]}>{hint}</Text>
        </View>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  mark: { position: "absolute", left: 828, top: 80, width: MARK, height: MARK },
  // Sous la croix, son libellé compris.
  column: { position: "absolute", left: LEFT, top: 158, bottom: 54, width: WIDTH, justifyContent: "center" },
  note: { ...fonts.medium, fontSize: 28, lineHeight: 40, marginTop: 20, marginBottom: 34 },
  hint: { flexDirection: "row", alignItems: "center", gap: 14, marginTop: 40 },
  hintText: { flexShrink: 1 },
});
