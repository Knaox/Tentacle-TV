import { memo, useEffect } from "react";
import { AccessibilityInfo, StyleSheet, Text } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { Icon } from "../../icons/Icon";
import { MOTION_ENABLED } from "../../motion/motion";
import { colors, fonts } from "../../theme/tokens";

/**
 * L'erreur d'une étape du jumelage, sous ses champs : le pictogramme d'alerte
 * et la phrase qui dit quoi faire — jamais par la couleur seule. Elle entre en
 * fondu et VoiceOver la lit à son arrivée : elle n'est pas focalisable, rien ne
 * la désigne autrement.
 */
export const PairingError = memo(function PairingError({ message }: { message: string }) {
  useEffect(() => {
    AccessibilityInfo.announceForAccessibility(message);
  }, [message]);
  return (
    <Animated.View entering={MOTION_ENABLED ? FadeIn.duration(200) : undefined} style={styles.error} accessibilityRole="alert">
      <Icon name="alert" size={34} color={colors.warningFg} />
      <Text style={styles.text}>{message}</Text>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  error: { flexDirection: "row", gap: 16, marginTop: 24 },
  text: { ...fonts.semibold, flex: 1, fontSize: 26, lineHeight: 36, color: colors.warningFg },
});
