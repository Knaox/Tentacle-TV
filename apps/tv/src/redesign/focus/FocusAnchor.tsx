import { memo } from "react";
import { StyleSheet } from "react-native";
import { FocusTarget } from "./FocusTarget";

/**
 * Ce qui TIENT le focus quand une page n'a encore rien à viser — un chargement,
 * une lecture qui s'ouvre : un point invisible, dans la marge. Sans lui, tvOS
 * n'a plus de focus et le Retour n'arrive nulle part. À démonter dès que la page
 * a une vraie cible : on ne doit jamais pouvoir y monter.
 */
export const FocusAnchor = memo(function FocusAnchor({ focusKey, label }: { focusKey: string; label?: string }) {
  return (
    <FocusTarget focusKey={focusKey} style={styles.anchor} accessibilityLabel={label}>
      {nothing}
    </FocusTarget>
  );
});

const nothing = () => null;

const styles = StyleSheet.create({
  anchor: { position: "absolute", left: 168, top: 96, width: 24, height: 24 },
});
