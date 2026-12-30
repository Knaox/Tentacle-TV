import { memo, useEffect } from "react";
import { AccessibilityInfo, StyleSheet, Text } from "react-native";
import { colors, fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";

/**
 * L'erreur d'une étape du jumelage : la phrase qui dit quoi faire, au pied de
 * la colonne, à la place de l'aide à la saisie. VoiceOver la lit à son arrivée :
 * elle n'est pas focalisable, rien ne la désigne autrement.
 */
export const PairingError = memo(function PairingError({ message }: { message: string }) {
  useEffect(() => {
    AccessibilityInfo.announceForAccessibility(message);
  }, [message]);
  return <Text style={styles.text} accessibilityRole="alert">{message}</Text>;
});

const styles = StyleSheet.create({
  text: raised({ ...fonts.semibold, fontSize: 25, lineHeight: 35.5, color: colors.warningFg }),
});
