import type { ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Rise, RiseGroup } from "../../motion/rise";
import { useRemoteHints } from "../../remote/remoteHints";
import { useSkin } from "../../skin/SkinProvider";
import { StateMascot } from "../../state/StateMascot";
import { STATE_BARE_INSET, stateColumns } from "../../state/StatePage";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";
import { PairingError } from "./PairingError";

/**
 * Une étape où l'on SAISIT (l'adresse, les identifiants) : le titre, ce qu'on
 * demande, les champs et les boutons à gauche, centrés dans la hauteur ; la
 * mascotte à droite, en peine quand l'étape a échoué. Au pied, comment saisir
 * avec cette télécommande — ou, à la même place, ce qui n'a pas marché.
 */
const { width: WIDTH, mascot: MASCOT } = stateColumns(STATE_BARE_INSET);

export function FormStage({ title, note, error = null, children }: {
  title: string;
  note: string;
  error?: string | null;
  children: ReactNode;
}) {
  const { t } = useTranslation("pairing");
  const skin = useSkin();
  const hints = useRemoteHints();
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <StateMascot center={MASCOT} crying={error !== null} />
      <View style={styles.column} pointerEvents="box-none">
        <RiseGroup>
          <Rise index={0}><DisplayTitle max={116} width={WIDTH} lines={1}>{title}</DisplayTitle></Rise>
          <Rise index={1}><Text style={[styles.note, { color: skin.ink2 }]} numberOfLines={2}>{note}</Text></Rise>
          <Rise index={2}>{children}</Rise>
          <Rise index={3} style={styles.foot}>
            {error !== null ? <PairingError message={error} /> : <Text style={[styles.hint, { color: skin.ink3 }]}>{t(hints.loginTyping)}</Text>}
          </Rise>
        </RiseGroup>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  column: { position: "absolute", left: STATE_BARE_INSET, top: 0, bottom: 0, width: WIDTH, justifyContent: "center" },
  note: raised({ ...fonts.medium, fontSize: 28, lineHeight: 39.76, marginTop: 20, marginBottom: 40 }),
  // Deux lignes : la phrase d'une erreur y tient, et rien ne se déplace quand elle paraît.
  foot: { marginTop: 44, minHeight: 71 },
  hint: raised({ ...fonts.medium, fontSize: 25, lineHeight: 35.5 }),
});
